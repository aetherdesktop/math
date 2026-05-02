use std::fs;
use std::path::Path;
use std::process::Command;

fn main() {
    let po_dir = Path::new("po");
    let out_dir = std::env::var("OUT_DIR").unwrap();
    let locale_dir = Path::new(&out_dir).join("locale");
    fs::create_dir_all(&locale_dir).ok();

    if po_dir.exists() {
        for entry in fs::read_dir(po_dir).expect("Read po dir") {
            let entry = entry.expect("Dir entry");
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("po") {
                let lang = path.file_stem().unwrap().to_str().unwrap();
                let mo_path = locale_dir.join(format!("{}.mo", lang));
                Command::new("msgfmt")
                    .arg(&path)
                    .arg("-o")
                    .arg(&mo_path)
                    .status()
                    .expect("Failed to run msgfmt. Install gettext.");
            }
        }
    }

    println!("cargo:rerun-if-changed=data/resources.gresource.xml");
    println!("cargo:rerun-if-changed=data/ui/window.ui");
    println!("cargo:rerun-if-changed=data/ui/history-entry.ui");
    println!("cargo:rerun-if-changed=data/style.css");
    println!("cargo:rerun-if-changed=data/org.aether.Math.svg");

    glib_build_tools::compile_resources(
        &["data", &out_dir],
        "data/resources.gresource.xml",
        "math.gresource",
    );
}
