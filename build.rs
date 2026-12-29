fn main() {
    println!("cargo:rerun-if-changed=assets/kite.ico");
    println!("cargo:rerun-if-changed=assets/kite.rc");
    embed_resource::compile("assets/kite.rc", embed_resource::NONE)
        .manifest_required()
        .expect("compile the Windows icon resource");
}
