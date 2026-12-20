fn main() {
    let char: char = '€';
    let str: &str = "€";
    println!("Char: {}", char);
    println!("Str: {}", str);

    let tupla: (i32, f64, bool) = (5, 10.0, true);
    println!("Primera posicion: {}", tupla.0);
    println!("Segunda posicion: {}", tupla.1);
    println!("Tercera posicion: {}", tupla.2);

    let array = [1, 2, 3];
    println!("{}", array[1]);
    //println!("{}", array[3]); esta operacion fallará porque no existe el elemento 3 del array, ya que se empieza a contar por 0
}