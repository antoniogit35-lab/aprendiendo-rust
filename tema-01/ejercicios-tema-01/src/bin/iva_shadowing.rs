const IVA: f64 = 0.21;

fn main() {
    let precio = 50.0;
    let descuento = precio * IVA;
    let precio = precio + descuento;
    println!("{}", precio);
}