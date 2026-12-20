*SESION 1*

let mut es mutable pero no permite reasignarle otro valor con un tipo distinto, es decir si hago un let precio que sea un numero no puedo hacer después un let precio que sea un texto

Si quisiera hacer eso tendría que usar un let solo y eso si me permite reasignarle valores y los tipos, si reasigno una variable la antigua queda oculta

Y también con let se puede digamos guardar un valor base, es decir si yo hago un let x = 5; y luego hago un let x = x + 1; es como si a la x le dieramos el valor de 5 + 1. A esto se le llama shadowing

También existen los const, en Rust la diferencia es que SIEMPRE debe obligatoriamente tener un tipo especificado y también debe conocerse al compilar, es decir tiene que ser un valor fijo que ha de saberse antes de iniciar el programa, generalmente se declaran antes del main

*SESION 2*

Tipos de datos en enteros

| Tipo  | Rango                                    | Uso típico              |
| ----- | ---------------------------------------- | ----------------------- |
| i32   | −2.147.483.648 a 2.147.483.647           | Entero por defecto      |
| i64   | Unos ±9 trillones                        | Cantidades grandes      |
| u8    | 0 a 255                                  | Bytes, valores pequeños |
| u32   | 0 a 4.294.967.295                        | Edades, contadores      |
| usize | Depende del sistema (64 bits en el tuyo) | Índices y longitudes    |

La i nos dice que puede tener negativos y la u que no puede tenerlos.

f es para decimales, lo mejor es f64 aunque se puede usar f32 ya que ocupa la mitad pero es menos preciso
bool es para booleanos
char para caracteres 
&str para cadenas de texto

as permite cambiar tipo, por ejemplo

let a: i32 = 5;
let b = a as f64;

Existen las tuplas que son grupos de valores que pueden mezclar tipos, es decir, el primer valor puede ser un i32, el segundo un bool y el tercero un &str y se acceden llamando al nombre de la tupla con un .0, .1 o .2

Los arrays son grupos de valores con el mismo tipo y un tamaño fijo