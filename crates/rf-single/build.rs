// FileSprint as one file. The portable zip (scripts/make-portable-zip.ps1) is put inside the program: the build is told where
// it is with FILESPRINT_PAYLOAD. Without it (an ordinary build of the workspace) the program is made empty and says so when run.
fn main() {
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    println!("cargo:rerun-if-env-changed=FILESPRINT_PAYLOAD");
    let payload = out.join("payload.zip");
    match std::env::var_os("FILESPRINT_PAYLOAD").filter(|p| !p.is_empty()) {
        Some(from) => {
            println!("cargo:rerun-if-changed={}", std::path::Path::new(&from).display());
            std::fs::copy(&from, &payload).expect("copy the portable zip named by FILESPRINT_PAYLOAD");
        }
        None => std::fs::write(&payload, b"").expect("write the empty payload"),
    }
    #[cfg(windows)]
    resources(&out);
}

#[cfg(windows)]
fn resources(out: &std::path::Path) {
    let ver = std::env::var("CARGO_PKG_VERSION").unwrap();
    let n: Vec<u32> = ver.split(['.', '-', '+']).take(3).map(|p| p.parse().unwrap_or(0)).collect();
    let commas = format!("{},{},{},0", n.first().unwrap_or(&0), n.get(1).unwrap_or(&0), n.get(2).unwrap_or(&0));
    let icon = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../rf-app/assets/filesprint.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    let icon = icon.display().to_string().replace('\\', "/");
    let rc = format!(
        "1 ICON \"{icon}\"\n1 VERSIONINFO\nFILEVERSION {commas}\nPRODUCTVERSION {commas}\nFILEOS 0x40004\nFILETYPE 0x1\nBEGIN\n  BLOCK \"StringFileInfo\"\n  BEGIN\n    BLOCK \"040904B0\"\n    BEGIN\n      VALUE \"CompanyName\", \"FileSprint\"\n      VALUE \"FileDescription\", \"FileSprint (one-file edition)\"\n      VALUE \"ProductName\", \"FileSprint\"\n      VALUE \"FileVersion\", \"{ver}\"\n      VALUE \"ProductVersion\", \"{ver}\"\n      VALUE \"OriginalFilename\", \"FileSprint.exe\"\n      VALUE \"LegalCopyright\", \"MIT License\"\n    END\n  END\n  BLOCK \"VarFileInfo\"\n  BEGIN\n    VALUE \"Translation\", 0x0409, 0x04B0\n  END\nEND\n"
    );
    let path = out.join("single.rc");
    std::fs::write(&path, rc).expect("write single.rc");
    embed_resource::compile(&path, embed_resource::NONE).manifest_optional().expect("embed the resources");
}
