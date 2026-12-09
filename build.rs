fn main() {
    println!("cargo:rerun-if-changed=assets/sudutwork.rc");
    println!("cargo:rerun-if-changed=assets/sudutwork.ico");
    println!("cargo:rerun-if-changed=assets/sudutwork.manifest");
    embed_resource::compile("assets/sudutwork.rc", embed_resource::NONE)
        .manifest_optional()
        .unwrap();
}
