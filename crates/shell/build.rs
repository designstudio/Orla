//! Gives the program its icons, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    println!("cargo:rerun-if-changed=../../VERSION");
    let version = include_str!("../../VERSION").trim();
    let parts: Vec<u16> = version.split('.').map(|v| v.parse().unwrap()).collect();
    let number = (u64::from(parts[0]) << 48) | (u64::from(parts[1]) << 32) | (u64::from(parts[2]) << 16);
    r.set_version_info(winresource::VersionInfo::FILEVERSION, number)
        .set_version_info(winresource::VersionInfo::PRODUCTVERSION, number)
        .set("FileVersion", version).set("ProductVersion", version)
        .set_icon("res/orla.ico")
        .set_manifest_file("res/smooth-desktop.manifest")
        .set("ProductName", "Orla")
        .set("FileDescription", "Orla")
        .set("CompanyName", "Orla")
        .set("OriginalFilename", "Orla.exe")
        .set("InternalName", "Orla")
        .set("LegalCopyright", "Smooth contributors, GPL-3.0. Files and Task Manager: (c) 2026 Lemxy, MIT or Apache-2.0");
    // The windows of the file manager (1) and the task manager (2), one icon for each look: see winrust_common::icons.
    for (part, id) in [("files", 120), ("tasks", 220)] {
        for look in 0..8 {
            r.set_icon_with_id(&format!("res/{part}/c{look}.ico"), &(id + look).to_string());
        }
    }
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
