slint::include_modules!();

fn main() {
    unsafe {
        std::env::set_var("SLINT_BACKEND", "winit-software");
    }

    let app = App::new().unwrap();
    app.run().unwrap();
}
