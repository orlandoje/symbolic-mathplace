//! On Windows, puts the logo into the .exe so Explorer and the taskbar show it.

fn main() {
    println!("cargo:rerun-if-changed=assets/icon/symbolic-mathplace.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // Only on a Windows machine, where `winresource` is available; cross-building is not used.
        #[cfg(windows)]
        {
            let mut resource = winresource::WindowsResource::new();
            resource.set_icon("assets/icon/symbolic-mathplace.ico");
            resource.set("ProductName", "Symbolic Mathplace");
            resource.set("FileDescription", "Symbolic Mathplace");
            // A release without its icon is a mistake worth stopping for.
            resource.compile().expect("could not embed the icon");
        }
    }
}
