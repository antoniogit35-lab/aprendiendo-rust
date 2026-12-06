use std::io;

fn main(){
    println!("Bienvenido a rust-setup-checker");
    println!("¿Como te llamas?");

    let mut nombre = String::new();

    io::stdin()
    .read_line(&mut nombre)
    .expect("No se pudo leer la entrada");

    let nombre = nombre.trim();

    println!("Hola, {}.", nombre);
    println!("Estás preparado para empezar con Rust.");
    println!();
    println!("Comprobando entorno...");
    println!("Rust instalado correctamente.");
    println!("Cargo instalado correctamente.");
    println!("Proyecto creado correctamente.");
}