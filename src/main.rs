use std::num::ParseIntError;
use crate::StateTask::{Pending, Completed,};

fn main() {
    let mut task_list: Vec<Task> = Vec::new();

    let mut task_id = 0;

    loop {
        menu();

        let mut option = String::new();
        std::io::stdin().read_line(&mut option).expect("Failed to read line");
        let option = option.trim();

        let mut task_description = String::new();
        let task_state = Pending;

        match option {
            // Nueva tarea
            "1" => {
                println!("\nTask description:");
                std::io::stdin().read_line(&mut task_description).expect("Failed to read line");
                let task_description = task_description.trim().to_string();

                let task = Task::new(task_id, task_description, task_state);

                let task = match task {
                    Ok(task) => task,
                    Err(_) => { println!("Ocurrió un error al intentar crear la tarea. Por favor, vuelva a intentarlo"); continue; }
                };

                add_task(&mut task_id, &mut task_list, task);
            },
            // Listar tareas
            "2" => {
                show_tasks(&mut task_list);
            },
            // Completar tareas
            "3" => {
                println!("\nIngrese la tarea que desea completar: ");
                let mut id = String::new();
                std::io::stdin().read_line(&mut id).expect("Failed to read line");
                let mut id = id.trim().parse::<u32>();

                complete_task(&mut id, &mut task_list);
            },
            // Salir
            "4" => { println!("Se ha completado la salida con éxito"); break;}
            _ => {
                println!("La opción no es válida, inténtalo nuevamente");
                continue;
            }
        }
    }
}

fn menu() {
    println!("\n--- MENÚ DE GESTIÓN DE TAREAS ---
    1. Agregar tarea
    2. Mostrar tareas
    3. Completar tarea
    4. Salir
    Elige una opción: ");
}

fn validate_id (id: &mut Result<u32, ParseIntError>, l: &mut Vec<Task>) -> bool {

    match id {
        Ok(id)=> {
            !l.is_empty() && l.len() >= *id as usize
        }
        Err(_) => {false},
    }
}

fn detail(t: &Task) {
    println!("\nID de la tarea: {}", t.id);
    println!("Descripción: {}", t.description);
    println!("Estado: {}\n", t.state.to_string());

    println!("[{}] {} - ({})", t.id, t.description, t.state.to_string());
}

fn add_task (c: &mut u32, l: &mut Vec<Task>, mut t: Task) {
    *c += 1;
    t.id = *c;
    l.push(t);
}

fn show_tasks (l: &mut Vec<Task>) {
    if !l.is_empty() {
        for t in l {
            detail(t);
        }
    } else {
        println!("No hay tareas disponibles");
    }
}

fn complete_task (id: &mut Result<u32, ParseIntError>, l: &mut Vec<Task>) {

    match validate_id(&mut *id, l) {
        true => {

            let id: u32 = match id {
                Ok(id) => *id,
                Err(_) => {return;},
            };

            for t in l {
                if t.id == id {
                    if t.state.to_string() == "PENDIENTE" {
                        t.state = Completed;
                        println!("Se ha modificado el estado de la tarea {}: (COMPLETADA)", t.id);
                    } else {
                        println!("La tarea ya se encuentra completada");
                    }
                }
            }
        },
        false => { println!("El ID ingresado no es válido"); println!("Solo están permitidos los IDs del 1 al {}", l.len());}
    }
}

enum StateTask {
    Pending,
    Completed,
}

impl StateTask {
    fn to_string(&self) -> String {
        match self {
            Pending => "PENDIENTE".to_string(),
            Completed => "COMPLETADA".to_string(),
        }
    }
}

struct Task {
    id: u32,
    description: String,
    state: StateTask,
}

impl Task {

    fn new(id: u32, description: String, state: StateTask) -> Result<Self, String> {

        if description.trim().is_empty() {
            Err("La descripción no debe estar vacía".to_string())
        } else {
            Ok(Self { id, description, state })
        }
    }
}