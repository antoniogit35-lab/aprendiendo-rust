use std::io;

fn main(){
    println!("Introduce un numero");
    let mut a = String::new();

    io::stdin()
        .read_line(&mut a)
        .expect("No se ha podido leer la entrada");

    let a : i32 = match a.trim().parse() {
        Ok(numero) => numero,
        Err(_) => {
            println!("No es un número válido");
            return;
        }
    };

    println!("Introduce otro numero");
    let mut b = String::new();

    io::stdin()
        .read_line(&mut b)
        .expect("No se ha podido leer la entrada");

    let b : i32 = match b.trim().parse() {
        Ok(numero2) => numero2,
        Err(_) => {
            println!("No es un número válido");
            return;
        }
    };

    let suma = a + b;

    println!("{} + {} = {}", a, b, suma);
}