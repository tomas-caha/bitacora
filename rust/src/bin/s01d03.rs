// Semana 1, día 3: condicionales
// Con una variable numero, mostrá si es par o impar.
// Probá con 7 y con 10.
// Listo cuando: 7 es impar y 10 es par.

fn main() {
    let mut numero = 7;  
    if numero % 2 == 0 {
        print!("{numero} es par y ");
    } else {
        print!("{numero} es impar y ");
    }
    numero = 10;
    if numero % 2 == 0 {
        print!("{numero} es par");
    } else {
        print!("{numero} es impar");
    }
}