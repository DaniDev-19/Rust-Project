use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug)]
struct Nota {
    id: usize,
    titulo: String,
    texto: String,
}

fn archivo_notas() -> PathBuf {
    PathBuf::from("notas.json")
}

fn cargar_notas() -> Result<Vec<Nota>, String> {
    let ruta = archivo_notas();
    if !ruta.exists() {
        return Ok(Vec::new());
    }
    let contenido = fs::read_to_string(&ruta).map_err(|e| e.to_string())?;
    serde_json::from_str(&contenido).map_err(|e| e.to_string())
}

fn guardar_notas(notas: &[Nota]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(notas).map_err(|e| e.to_string())?;
    fs::write(archivo_notas(), json).map_err(|e| e.to_string())
}

fn editar_nota(
    notas: &mut Vec<Nota>,
    id: usize,
    titulo: Option<String>,
    texto: Option<String>,
) -> Result<(), String> {
    let nota = notas
        .iter_mut()
        .find(|n| n.id == id)
        .ok_or_else(|| format!("No existe la nota con id {id}"))?;

    if let Some(nuevo_titulo) = titulo {
        nota.titulo = nuevo_titulo;
    }
    if let Some(nuevo_texto) = texto {
        nota.texto = nuevo_texto;
    }

    Ok(())
}

fn eliminar_nota(notas: &mut Vec<Nota>, id: usize) -> Result<(), String> {
    let antes = notas.len();
    notas.retain(|n| n.id != id);

    if notas.len() == antes {
        return Err(format!("No existe la nota con id {id}"));
    }

    Ok(())
}

fn ejecutar() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    let comando = args.get(1).map(|s| s.as_str()).unwrap_or("ayuda");

    match comando {
        "add" => {
            let titulo = args
                .get(2)
                .cloned()
                .unwrap_or_else(|| "Sin título".to_string());
            let texto = args.get(3).cloned().unwrap_or_default();

            let mut notas = cargar_notas()?;
            let nuevo_id = notas.last().map(|n| n.id + 1).unwrap_or(1);
            notas.push(Nota {
                id: nuevo_id,
                titulo,
                texto,
            });
            guardar_notas(&notas)
        }
        "edit" => {
            let id: usize = args
                .get(2)
                .ok_or_else(|| "Falta el id. Uso: edit <id> [titulo] [texto]".to_string())?
                .parse()
                .map_err(|_| "El id debe ser un número entero".to_string())?;

            let titulo = args.get(3).cloned();
            let texto = args.get(4).cloned();

            let mut notas = cargar_notas()?;
            editar_nota(&mut notas, id, titulo, texto)?;
            guardar_notas(&notas)
        }
        "delete" => {
            let id: usize = args
                .get(2)
                .ok_or_else(|| "Falta el id. Uso: delete <id>".to_string())?
                .parse()
                .map_err(|_| "El id debe ser un número entero".to_string())?;

            let mut notas = cargar_notas()?;
            eliminar_nota(&mut notas, id)?;
            guardar_notas(&notas)
        }
        "list" => {
            let notas = cargar_notas()?;
            for n in notas {
                println!("[{}] {} — {}", n.id, n.titulo, n.texto);
            }
            Ok(())
        }
        _ => {
            println!("Uso:");
            println!("  cargo run -- add \"Título\" \"Texto\"");
            println!("  cargo run -- list");
            println!("  cargo run -- edit <id> [titulo] [texto]");
            println!("  cargo run -- delete <id>");
            Ok(())
        }
    }
}

fn main() {
    if let Err(err) = ejecutar() {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }
}