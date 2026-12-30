fn main() {
    let nombre= "Tomás";
    let horas_semanales = 97;
    let mut horas = 0;
    let minutos:i32;
    if horas <= horas_semanales {
        horas += 1;
    }
    minutos = horas * 60;
    println!("Hola, {nombre}. Llevás {horas} horas y {minutos} minutos de Rust.");
}