//! The web app is embedded in the binary. Before its first build the folder may not exist yet.
fn main() {
    std::fs::create_dir_all("../../web/dist").expect("web/dist is creatable");
    println!("cargo:rerun-if-changed=src/sql");
}
