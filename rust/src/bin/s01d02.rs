// Semana 1, día 2: tipos numéricos
// Convertí 25.0 grados Celsius a Fahrenheit (C * 9 / 5 + 32).
// Usá f64.
// Listo cuando: muestra 77.

fn main() {
    let celsius = 25.0;
    let fahrenheit: f64 = celsius * 9.0 / 5.0 + 32.0;
    println!("{celsius} °C son {fahrenheit} °F");
}
