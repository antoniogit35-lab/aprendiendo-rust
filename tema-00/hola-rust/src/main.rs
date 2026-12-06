use std::io;

fn main(){
    println!("¿Como te llamas?");

    let mut nombre = String::new();

    io::stdin()
    .read_line(&mut nombre)
    .expect("No se pudo leer la entrada");

    let nombre = nombre.trim();

    println!("Hola, {}, bienvenido a Rust.", nombre);
}