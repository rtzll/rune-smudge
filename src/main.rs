#[cfg(not(target_arch = "wasm32"))]
fn main() {
    rune_smudge::run();
}

#[cfg(target_arch = "wasm32")]
fn main() {}
