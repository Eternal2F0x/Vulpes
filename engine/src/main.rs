fn main() {
    if let Err(error) = vulpes_engine::platform::window::run() {
        eprintln!("Erreur : {error}");
    }
}