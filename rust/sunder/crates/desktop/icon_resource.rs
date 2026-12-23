// Shared by the app's and the installer's build scripts (`include!`d, so it carries no `use` at the top).
//
// Compiles a one-line resource script naming `icon.ico` as icon 1 and links the result into the crate's binaries, so
// Explorer, the Start-menu shortcut and Apps & features (which point at "<exe>,0") show the Sunder icon. At run time
// `app_icon.rs` loads the same resource for the window. Windows MSVC targets only.

/// Embeds `ico` as icon 1 of every binary of the crate being built.
fn embed_app_icon(ico: &std::path::Path) {
    use std::{env, fs, path::PathBuf, process::Command};
    println!("cargo:rerun-if-changed={}", ico.display());
    println!("cargo:rerun-if-env-changed=RC");
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    let script = out.join("app_icon.rc");
    // The path is a C string literal in the script: escape its backslashes. rc.exe reads scripts in the ANSI code page
    // unless told otherwise, so the pragma keeps a non-ASCII checkout path (the script is UTF-8) intact.
    let path = ico.display().to_string().replace('\\', "\\\\");
    fs::write(&script, format!("#pragma code_page(65001)\n1 ICON \"{path}\"\n")).expect("write app_icon.rc");
    let res = out.join("app_icon.res");
    let rc = find_rc().expect(
        "rc.exe (the Windows SDK resource compiler) was not found: install the Windows SDK, or set RC to rc.exe",
    );
    let status = Command::new(&rc)
        .arg("/fo")
        .arg(&res)
        .arg(&script)
        .status()
        .unwrap_or_else(|e| panic!("{}: {e}", rc.display()));
    assert!(status.success(), "{} failed on {}", rc.display(), script.display());
    // link.exe takes a compiled .res as an input file.
    println!("cargo:rustc-link-arg-bins={}", res.display());
}

/// rc.exe: `RC`, else the SDK that vcvars set up (the project's msvc-env.ps1, a developer prompt), else the newest SDK
/// under the Windows Kits root the SDK installer registered (KitsRoot10, as rustc's own MSVC discovery reads it), else
/// under the default Windows Kits folder. Cargo finds link.exe without vcvars, so the build must not need them either.
fn find_rc() -> Option<std::path::PathBuf> {
    use std::{env, fs, path::PathBuf, process::Command};
    if let Some(rc) = env::var_os("RC") {
        return Some(PathBuf::from(rc));
    }
    let host = if cfg!(target_arch = "aarch64") { "arm64" } else { "x64" };
    if let Some(bin) = env::var_os("WindowsSdkVerBinPath") {
        let rc = PathBuf::from(bin).join(host).join("rc.exe");
        if rc.is_file() {
            return Some(rc);
        }
    }
    if let Some(rc) = env::split_paths(&env::var_os("PATH").unwrap_or_default()).map(|d| d.join("rc.exe")).find(|p| p.is_file()) {
        return Some(rc);
    }
    // `reg query` prints "    KitsRoot10    REG_SZ    C:\Program Files (x86)\Windows Kits\10\".
    let registered = Command::new("reg")
        .args(["query", r"HKLM\SOFTWARE\Microsoft\Windows Kits\Installed Roots", "/v", "KitsRoot10"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|text| text.lines().find_map(|l| l.split_once("REG_SZ").map(|(_, v)| PathBuf::from(v.trim()))));
    let default = env::var_os("ProgramFiles(x86)").map(|p| PathBuf::from(p).join("Windows Kits").join("10"));
    let version = |p: &PathBuf| -> Vec<u32> {
        p.file_name().and_then(|n| n.to_str()).map(|n| n.split('.').filter_map(|v| v.parse().ok()).collect()).unwrap_or_default()
    };
    [registered, default].into_iter().flatten().find_map(|root| {
        fs::read_dir(root.join("bin"))
            .ok()?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.join(host).join("rc.exe").is_file())
            .max_by_key(version)
            .map(|p| p.join(host).join("rc.exe"))
    })
}
