//! On Windows, `craftcrew-app.exe` gets the app icon (`assets/CraftCrew.ico`, made from
//! `assets/icon.png`) and its version, for Explorer and the taskbar. It needs a resource compiler:
//! `rc.exe` with the MSVC toolchain, `windres` with GNU (`x86_64-w64-mingw32-windres` from
//! `brew install mingw-w64` when built from a Mac). Without one the build goes on without the icon.

fn main() {
    println!("cargo:rerun-if-changed=../../assets/CraftCrew.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../../assets/CraftCrew.ico").set("FileDescription", "CraftCrew").set("ProductName", "CraftCrew");
    if let Err(e) = res.compile() {
        println!("cargo:warning=craftcrew-app.exe is built without its icon: {e}");
    }
}
