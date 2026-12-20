fn main() {
    let x: u8 = 255;
    //let sumau8 = x + 1; esta operacion provocará fallo de overflow
    let sumau8 = x + 0;
    println!("{}", sumau8);

    let a: i32 = 5;
    let b: f64 = 10.0;
    let c = a as f64 + b;
    println!("{}", c);

    let division: f64 = 10.0/3.0;
    println!("{:.2}", division);
}