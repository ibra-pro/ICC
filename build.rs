fn main() {
    slint_build::compile("ui/main.slint").expect("failed to compile ICC UI");
    #[cfg(target_os = "windows")]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/icc.ico");
        res.set("FileDescription", "ICC Control Center");
        res.set("ProductName", "ICC Control Center");
        res.compile().expect("failed to embed ICC application icon");
    }
    println!("cargo:rerun-if-changed=assets/icc.ico");
    println!("cargo:rerun-if-changed=assets/icc-logo.png");
}
