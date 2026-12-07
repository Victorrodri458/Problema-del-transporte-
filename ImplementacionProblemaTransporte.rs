use std::io::{self, Write};
use good_lp::{variables, variable, default_solver, SolverModel, constraint, Solution};


// Función auxiliar para leer números decimales (f64) desde la consola sin errores
fn leer_numero(mensaje: &str) -> f64 {
    loop {
        print!("{}", mensaje);
        io::stdout().flush().unwrap(); // Asegura que el mensaje salga antes de esperar el texto

        let mut entrada = String::new();
        io::stdin().read_line(&mut entrada).expect("Error al leer la línea");

        match entrada.trim().parse::<f64>() {
            Ok(num) => return num,
            Err(_) => println!("Por favor, ingresa un número válido (ej. 100 o 15.5)."),
        }
    }
}

// Función auxiliar para leer números enteros (usize) para las cantidades de filas/columnas
fn leer_entero(mensaje: &str) -> usize {
    loop {
        print!("{}", mensaje);
        io::stdout().flush().unwrap();

        let mut entrada = String::new();
        io::stdin().read_line(&mut entrada).expect("Error al leer la línea");

        match entrada.trim().parse::<usize>() {
            Ok(num) if num > 0 => return num,
            _ => println!("Por favor, ingresa un número entero mayor a 0."),
        }
    }
}

fn main() {
    println!("=========================================================");
    println!("   SOLUCIONADOR INTERACTIVO DE PROBLEMAS DE TRANSPORTE   ");
    println!("=========================================================\n");

    // 1. PEDIR DIMENSIONES
    let num_fabricas = leer_entero("¿Cuántas fábricas (orígenes) hay?: ");
    let num_destinos = leer_entero("¿Cuántos destinos hay?: ");

    // 2. PEDIR OFERTAS
    println!("\n--- INGRESO DE OFERTAS ---");
    let mut oferta = Vec::with_capacity(num_fabricas);
    for i in 0..num_fabricas {
        let valor = leer_numero(&format!("Oferta disponible en Fábrica {}: ", i + 1));
        oferta.push(valor);
    }

    // 3. PEDIR DEMANDAS
    println!("\n--- INGRESO DE DEMANDAS ---");
    let mut demanda = Vec::with_capacity(num_destinos);
    for j in 0..num_destinos {
        let valor = leer_numero(&format!("Demanda requerida en Destino {}: ", j + 1));
        demanda.push(valor);
    }

    // Validación rápida para avisarte si el problema está balanceado
    let suma_oferta: f64 = oferta.iter().sum();
    let suma_demanda: f64 = demanda.iter().sum();
    
    // NUEVO: Imprimimos las sumas en pantalla para comprobar
    println!("\n--- VERIFICACIÓN DE BALANCE ---");
    println!("Oferta Total calculada: {}", suma_oferta);
    println!("Demanda Total calculada: {}", suma_demanda);
    println!("-------------------------------\n");

    if (suma_oferta - suma_demanda).abs() > 0.001 {
        println!("\n[AVISO]: La oferta total ({}) no es igual a la demanda total ({}).", suma_oferta, suma_demanda);
        println!("Con restricciones exactas (==), el problema podría no tener solución.\n");
    }

    // 4. PEDIR MATRIZ DE COSTOS
    println!("\n--- INGRESO DE COSTOS UNITARIOS ---");
    let mut costos = Vec::with_capacity(num_fabricas);
    for i in 0..num_fabricas {
        let mut fila_costos = Vec::with_capacity(num_destinos);
        for j in 0..num_destinos {
            let costo = leer_numero(&format!("Costo de Fábrica {} -> Destino {}: ", i + 1, j + 1));
            fila_costos.push(costo);
        }
        costos.push(fila_costos);
    }

    // =========================================================
    // 5. CONSTRUCCIÓN Y RESOLUCIÓN DEL MODELO SIMPLEX
    // =========================================================
    let mut vars = variables!();
    let mut x = Vec::with_capacity(num_fabricas);
    for _i in 0..num_fabricas {
        let mut fila_variables = Vec::with_capacity(num_destinos);
        for _j in 0..num_destinos {
            fila_variables.push(vars.add(variable().min(0.0)));
        }
        x.push(fila_variables);
    }

    // Función Objetivo
    let mut funcion_objetivo = costos[0][0] * x[0][0];
    for i in 0..num_fabricas {
        for j in 0..num_destinos {
            if i == 0 && j == 0 { continue; }
            funcion_objetivo = funcion_objetivo + costos[i][j] * x[i][j];
        }
    }

    let mut problema = vars.minimise(&funcion_objetivo).using(default_solver);

    // Restricciones de Oferta
    for i in 0..num_fabricas {
        let mut suma_fila = 1.0 * x[i][0];
        for j in 1..num_destinos {
            suma_fila = suma_fila + x[i][j];
        }
        problema = problema.with(constraint!(suma_fila == oferta[i]));
    }

    // Restricciones de Demanda
    for j in 0..num_destinos {
        let mut suma_columna = 1.0 * x[0][j];
        for i in 1..num_fabricas {
            suma_columna = suma_columna + x[i][j];
        }
        problema = problema.with(constraint!(suma_columna == demanda[j]));
    }

    // =========================================================
    // 6. RESULTADOS
    // =========================================================
        println!("\nCalculando solución óptima...");
    
    // --- INICIO DEL CRONÓMETRO ---
    let tiempo_inicio = std::time::Instant::now();
    match problema.solve() {
        Ok(solucion) => {
            println!("\n=========================================");
            println!("         ¡SOLUCIÓN ÓPTIMA ENCONTRADA!     ");
            println!("=========================================");
            
            for i in 0..num_fabricas {
                for j in 0..num_destinos {
                    let envios = solucion.value(x[i][j]);
                    // Solo resaltamos las rutas que sí se usan (mayores a 0)
                    if envios > 0.0001 {
                        println!("* Fábrica {} -> Destino {}: {:.2} unidades (Costo: ${:.2})", 
                            i + 1, j + 1, envios, envios * costos[i][j]);
                    } else {
                        println!("  Fábrica {} -> Destino {}: 0.00 unidades", i + 1, j + 1);
                    }
                }
            }
            
             println!("-----------------------------------------");
            
            // --- FIN DEL CRONÓMETRO ---
            let duracion = tiempo_inicio.elapsed();
            println!("Tiempo de resolución del algoritmo: {:?}", duracion);
            
            println!("COSTO TOTAL MÍNIMO: ${:.2}", solucion.eval(&funcion_objetivo));
            println!("=========================================");
        }
        Err(e) => {
            println!("\nNo se encontró solución (verifica que la oferta y demanda estén balanceadas).");
            println!("Detalle técnico: {:?}", e);
        }
    }
}
