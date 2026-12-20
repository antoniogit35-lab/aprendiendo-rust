const IVA: f64 = 0.21;

fn main() {
    let precio = 50.0;
    let mut total = precio;
    total = total + precio * IVA;
    println!("Base: {}€", precio);
    println!("Total con IVA: {}€", total);
}