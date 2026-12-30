// Semana 1, día 4: bucles
// Sumá los números del 1 al 100 con for.
// Listo cuando: muestra 5050.

fn main() {
    let mut suma = 0;
    for i in 1..101 {
        suma = suma + i;
    }
    println!("{suma}")
}
