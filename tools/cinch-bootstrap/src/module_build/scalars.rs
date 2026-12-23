//! Give LLVM the provider's scalar implementations at the call site.
//! The provider remains the owner of the symbols. Its checked package
//! and the frontend's canonical IR are unaffected by this backend choice.
use super::*;

pub(super) struct Imports {
    directory: sys::TempDir,
    digest: String,
}

impl Imports {
    pub(super) fn configure(&self, command: &mut Vec<String>, key: Option<&mut Vec<String>>) {
        command.extend([
            "-Xclang".into(),
            "-mlink-builtin-bitcode".into(),
            "-Xclang".into(),
            path_str(&self.directory.path().join("scalar.bc")),
        ]);
        if let Some(flags) = key {
            flags.push(format!("scalar-bitcode={}", self.digest));
        }
    }
}

impl Base {
    pub(crate) fn with_scalar_imports(
        provider: &bootstrap::ProviderInfo,
        out: &Path,
        clang: &str,
    ) -> Result<Self, String> {
        // Preparing the bitcode and indexing the packed interfaces only
        // read the selected provider. Neither needs the other's result.
        thread::scope(|scope| {
            let imports = scope.spawn(|| Imports::build(provider, clang));
            let mut base = Self::from_provider(provider, out, clang)?;
            base.scalar_imports = imports
                .join()
                .map_err(|_| "scalar import worker panicked")??
                .map(Arc::new);
            Ok(base)
        })
    }
}

impl Base {
    /// This base with the provider's scalar implementations given to LLVM at
    /// each call site of an optimised build, as `with_scalar_imports` gives a
    /// provider's. They come from the `library.ll` beside the base object,
    /// which must be the IR the interface package records; unchanged when the
    /// library defines none.
    pub fn import_scalars(mut self, clang: &str) -> Result<Self, String> {
        let path = sys::resolve_path(&self.object.with_file_name("library.ll"));
        let bytes = io(fs::read(&path))?;
        if self.manifest.get_str("ir_content_hash")
            != Some(crate::bootstrap_interfaces::content_hash(&bytes).as_str())
        {
            return Err(format!("{} is not the IR of the base's interfaces", path.display()));
        }
        self.scalar_imports = Imports::from_ir(&self.target, &bytes, clang)?.map(Arc::new);
        Ok(self)
    }
}

impl Imports {
    fn build(provider: &bootstrap::ProviderInfo, clang: &str) -> Result<Option<Self>, String> {
        let target = text(field(&provider.configuration, "target")?)?;
        let (_, bytes) = crate::base_artifact::library_ir_bytes(provider)?;
        Self::from_ir(target, &bytes, clang)
    }

    fn from_ir(target: &str, bytes: &[u8], clang: &str) -> Result<Option<Self>, String> {
        let ir = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
        let source = scalar_definitions(ir);
        if source.is_empty() {
            return Ok(None);
        }
        let directory = io(sys::TempDir::new("cinch-scalar-"))?;
        let dir = directory.path();
        io(fs::write(dir.join("scalar.ll"), source))?;
        let result = io(Command::new(clang)
            .current_dir(dir)
            .args([
                "-target",
                target,
                "-Wno-override-module",
                "-O1",
                "-emit-llvm",
                "-c",
                "scalar.ll",
                "-o",
                "scalar.bc",
            ])
            .output())?;
        if !result.status.success() {
            return Err(format!(
                "provider scalar bitcode: {}",
                String::from_utf8_lossy(&result.stderr)
            ));
        }
        let digest = io(sha256::file_hash(&dir.join("scalar.bc")))?;
        Ok(Some(Self { directory, digest }))
    }
}

// Recognize the provider emitter's one-block integer functions only.
// Never propagate codegen attributes such as probe-stack into callers.
// Omitted or unfamiliar definitions keep their original external calls.
fn scalar_definitions(ir: &str) -> String {
    let attrs: BTreeSet<_> = ir
        .split("\nattributes ")
        .skip(1)
        .filter_map(|line| {
            let (id, body) = line.lines().next()?.split_once(" = { ")?;
            let words: BTreeSet<_> = body.split_ascii_whitespace().collect();
            (["alwaysinline", "memory(none)", "norecurse", "nounwind"]
                .iter()
                .all(|w| words.contains(w))
                && !body.contains("target-"))
            .then_some(id)
        })
        .collect();
    let mut leaves = BTreeMap::new();
    let mut wrappers = Vec::new();
    for def in ir.split("\ndefine ").skip(1) {
        let Some((header, rest)) = def.split_once('\n') else {
            continue;
        };
        let Some((signature, attr)) = header.strip_suffix(" {").and_then(|h| h.rsplit_once(' '))
        else {
            continue;
        };
        if !attrs.contains(attr) {
            continue;
        }
        let Some((ret, function)) = signature.split_once(" @\"") else {
            continue;
        };
        let Some((name, params)) = function.strip_suffix(')').and_then(|x| x.split_once("\"("))
        else {
            continue;
        };
        if !integer(ret)
            || !params.split(", ").all(|p| {
                p.is_empty()
                    || p.split_once(' ').is_some_and(|(ty, arg)| {
                        integer(ty) && arg.strip_prefix("noundef ").unwrap_or(arg).starts_with('%')
                    })
            })
        {
            continue;
        }
        let Some((body, _)) = rest.split_once("\n}") else {
            continue;
        };
        if body.contains(['!', '{', ';', '\\']) || name.contains(['"', '\\']) {
            continue;
        }
        let Some(dep) = dependency(body) else {
            continue;
        };
        let text = format!("define {signature} alwaysinline {{\n{body}\n}}\n");
        match dep {
            None => {
                leaves.insert(name, text);
            }
            Some(callee) => wrappers.push((callee, text)),
        }
    }
    let mut out = String::new();
    for (callee, text) in wrappers {
        if leaves.contains_key(callee) {
            out.push_str(&text);
        }
    }
    for text in leaves.values() {
        out.push_str(text);
    }
    out
}

fn integer(ty: &str) -> bool {
    matches!(ty, "i1" | "i8" | "i16" | "i32" | "i64" | "i128")
}

// A wrapper may call one scalar leaf. No memory, globals, indirect
// calls, target intrinsics, metadata, or additional declarations.
fn dependency(body: &str) -> Option<Option<&str>> {
    let mut dep = None;
    for line in body.lines().map(str::trim) {
        if line.is_empty() || line == "entry:" {
            continue;
        }
        if line.starts_with("ret i") && !line.contains('@') {
            continue;
        }
        let (_, rhs) = line.strip_prefix('%')?.split_once(" = ")?;
        let op = rhs.split_once(' ')?.0;
        match op {
            "add" | "sub" | "mul" | "and" | "or" | "xor" | "shl" | "ashr" | "lshr" | "icmp"
            | "select" | "trunc" | "zext" | "sext" | "bitcast"
                if !rhs.contains('@') => {}
            "call" if dep.is_none() && rhs.matches('@').count() == 1 => {
                dep = Some(rhs.split_once("@\"")?.1.split_once("\"(")?.0)
            }
            _ => return None,
        }
    }
    Some(dep)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_closed_scalar_implementations_cross_the_module_boundary() {
        let ir = r#"
define i64 @"math.wrapper"(i64 noundef %x) #3 {
entry:
  %r = call i64 @"math.step"(i64 %x)
  ret i64 %r
}
define i64 @"math.step"(i64 %x) #3 {
  %r = add i64 %x, 1
  ret i64 %r
}
define i64 @"math.open"(i64 %x) #3 {
  %r = call i64 @"external"(i64 %x)
  ret i64 %r
}
define i64 @"math.read"(i64 %x) #3 {
  %r = load i64, ptr @data
  ret i64 %r
}
define i64 @"math.feature"(i64 %x) #4 {
  ret i64 %x
}
define i64 @"math.ordinary"(i64 %x) #5 {
  ret i64 %x
}
attributes #3 = { "probe-stack"="inline-asm" alwaysinline memory(none) norecurse nounwind }
attributes #4 = { "target-features"="+aes" alwaysinline memory(none) norecurse nounwind }
attributes #5 = { memory(none) norecurse nounwind }
"#;
        let selected = scalar_definitions(ir);
        assert_eq!(selected.matches("define ").count(), 2);
        assert!(selected.contains("define i64 @\"math.step\""));
        assert!(selected.contains("define i64 @\"math.wrapper\""));
        assert!(!selected.contains("probe-stack"));
        assert!(scalar_definitions(&ir.replace("add i64", "load i64")).is_empty());
    }

    fn base_beside(ir: &[u8], recorded: &[u8]) -> (sys::TempDir, Base) {
        let dir = sys::TempDir::new("cinch-import-scalars-").unwrap();
        fs::write(dir.path().join("library.ll"), ir).unwrap();
        let path = |name: &str| dir.path().join(name);
        let base = Base {
            scalar_imports: None,
            runtime: path("libcinchruntime.a"),
            object: path("library.o"),
            object_sha: String::new(),
            interface_package: path("interfaces.cpk"),
            interface_package_sha: String::new(),
            target: "x86_64-unknown-linux-gnu".into(),
            manifest: json::obj([(
                "ir_content_hash",
                Json::Str(crate::bootstrap_interfaces::content_hash(recorded)),
            )]),
            rows: BTreeMap::new(),
            identity: String::new(),
            stub: path("stub.o"),
            stub_sha: String::new(),
            stub_fnv: String::new(),
        };
        (dir, base)
    }

    #[test]
    fn a_base_imports_scalars_only_from_the_ir_its_interfaces_record() {
        let step = "\ndefine i64 @\"math.step\"(i64 %x) #3 {\n  %r = add i64 %x, 1\n  ret i64 %r\n}\n\
            attributes #3 = { alwaysinline memory(none) norecurse nounwind }\n";
        // Another library's IR is refused before clang runs.
        let (_dir, base) = base_beside(step.as_bytes(), b"other IR");
        let refused = base.import_scalars("/nonexistent/clang").err().unwrap();
        assert!(refused.contains("is not the IR of the base's interfaces"), "{refused}");
        // The recorded IR with no scalar implementation leaves the base as it was.
        let plain = "\ndefine i64 @\"math.open\"(i64 %x) {\n  ret i64 %x\n}\n";
        let (_dir, base) = base_beside(plain.as_bytes(), plain.as_bytes());
        assert!(base.import_scalars("/nonexistent/clang").unwrap().scalar_imports.is_none());
        // The recorded IR with one gives the base its bitcode.
        let clang = std::env::var("CINCH_CLANG").unwrap_or_else(|_| "clang".into());
        let (_dir, base) = base_beside(step.as_bytes(), step.as_bytes());
        let imports = base.import_scalars(&clang).unwrap().scalar_imports.unwrap();
        assert!(imports.directory.path().join("scalar.bc").is_file());
        assert_eq!(imports.digest.len(), 64);
    }

    #[test]
    fn cache_tracks_import_content_independently_of_the_build_directory() {
        fn keys(digest: &str) -> (Vec<String>, Vec<String>) {
            let imports = Imports {
                directory: sys::TempDir::new("cinch-keys-").unwrap(),
                digest: digest.into(),
            };
            let mut command = vec![];
            let mut flags = vec![];
            imports.configure(&mut command, Some(&mut flags));
            (command, flags)
        }
        let (first, flags) = keys("one");
        let (second, other) = keys("one");
        assert_ne!(first, second);
        assert_eq!(flags, other);
        assert_ne!(flags, keys("two").1);
    }
}
