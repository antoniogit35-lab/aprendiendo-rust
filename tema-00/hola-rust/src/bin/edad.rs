use std::io;

fn main(){
    println!("Cual es tu edad");

    let mut edad = String::new();

    io::stdin()
    .read_line(&mut edad)
    .expect("No se ha podido leer la entrada");

    let edad: u32 = match edad.trim().parse() {
    Ok(numero) => numero,
    Err(_) => {
        println!("Eso no es una edad válida.");
        return;
    }
};

    println!("Tienes {} años.", edad);
}