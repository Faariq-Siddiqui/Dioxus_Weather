//! Re-exports every key in `.env` as a `cargo:rustc-env` variable so the
//! WASM build can bake them in at compile time via `env!`/`option_env!`.
//! A browser has no process environment to read `.env` from at runtime.

fn main() {
    println!("cargo:rerun-if-changed=.env");

    if let Ok(iter) = dotenvy::dotenv_iter() {
        for (key, value) in iter.flatten() {
            println!("cargo:rustc-env={}={}", key, value);
        }
    }
}
