use std::io::{stdout, Write};
use crate::Tecla;
use rand::Rng;

const ANCHO: usize = 80;
const ALTO: usize = 24;

#[derive(Clone, Copy)]
struct Posicion {
    x: usize,
    y: usize,
} #[derive(Clone, Copy)]
  struct PowerUp {
    pos: Posicion,
    activo: bool,
    contador: usize,
}

#[derive(Clone, Copy)]
struct Disparo {
    pos: Posicion,
    direccion: i32,
}   #[derive(Clone, Copy)]
struct NaveEspecial {
    pos: Posicion,
    activo: bool,
    direccion: i32,
    contador : usize,
}

#[derive(Clone, Copy)]
struct Enemigo {
    pos: Posicion,
    activo: bool,
}#[derive(Clone, Copy)]
struct DisparoEnemigo {
    pos: Posicion,
    direccion: i32
} #[derive(Clone, Copy)]
struct VectorDisparosEnemigos {
    dimension : usize,
    elementos : [DisparoEnemigo;20],
    contador : usize,
}

struct VectorDisparos {
    dimension: usize,
    elementos: [Disparo; 20],
}            
           impl PowerUp {
    fn new() -> Self {
        Self {
            pos: Posicion { x: rand::thread_rng().gen_range(2..ANCHO-2), y: ALTO - 2 },
            activo: false,
            contador: 0,
        }
    }
}

                        impl VectorDisparosEnemigos {
                            fn new() -> Self {
                                Self {
                                    dimension: 0,
                                    elementos: [DisparoEnemigo { pos: Posicion { x: 0, y: 0 }, direccion: 0 }; 20],
                                      contador : 0,                                
                                }
                            }
                                    fn add (&mut self, disparoenemigo:DisparoEnemigo) {
                                        if self.dimension < 20 {
                                            self.elementos[self.dimension] = disparoenemigo;
                                            self.dimension+=1;
                                        }
                                    }
                                    fn actualizar(&mut self) {
                                                let mut i = 0;
                                                while i < self.dimension {
                                                    let mut disparo = self.elementos[i];
                                                    disparo.pos.y = (disparo.pos.y as i32 + disparo.direccion) as usize;

                                                    if disparo.pos.y >= ALTO {
                                                        for j in i..self.dimension.saturating_sub(1) {
                                                            self.elementos[j] = self.elementos[j + 1];
                                                        }
                                                        self.dimension -= 1;
                                                    } else {
                                                        self.elementos[i] = disparo;
                                                        i += 1;
                                                    }
                                                }
                                            }
                        }
impl NaveEspecial {
    fn new() -> Self {
        Self {
           pos: Posicion { x: rand::thread_rng().gen_range(2..ANCHO-2), y: 2 },
            activo: true,
            direccion: 1,
            contador : 0,
        }
    }
    fn mover(&mut self) {
        if self.activo == false {
            self.contador+=1;
            if self.contador >= 20 {
                self.activo = true;
                self.contador = 0;
                self.pos = Posicion { x: rand::thread_rng().gen_range(2..ANCHO-2), y: 2 };
            }
            return;
        }
    self.pos.y = (self.pos.y as i32 + self.direccion) as usize;
    if self.pos.y > ALTO-3 {
        self.direccion = -1;
    }
    else if  self.pos.y < 2 {
        self.direccion = 1;
    }
} 
} 
impl VectorDisparos {
    fn new() -> Self {
        Self {
            dimension: 0,
            elementos: [Disparo { pos: Posicion { x: 0, y: 0 }, direccion: 0 }; 20],
        }
    }

    fn dim(&self) -> usize { self.dimension }

    fn add(&mut self, disparo: Disparo) {
        if self.dimension < 20 {
            self.elementos[self.dimension] = disparo;
            self.dimension += 1;
        }
    }

    fn actualizar(&mut self) {
        let mut i = 0;
        while i < self.dimension {
            let mut disparo = self.elementos[i];
            disparo.pos.y = (disparo.pos.y as i32 + disparo.direccion) as usize;

            if disparo.pos.y >= ALTO || disparo.pos.y == 0 {
                for j in i..self.dimension.saturating_sub(1) {
                    self.elementos[j] = self.elementos[j + 1];
                }
                self.dimension -= 1;
            } else {
                self.elementos[i] = disparo;
                i += 1;
            }
        }
    }
}

struct Jugador {
    pos: Posicion,
    vidas: u32,
}

impl Jugador {
    fn new() -> Self {
        Self {
            pos: Posicion { x: ANCHO / 2, y: ALTO - 2 },
            vidas: 3,
        }
    }

    fn mover(&mut self, tecla: crate::input::Tecla) {
        match tecla {
            crate::input::Tecla::FlechaIzquierda => if self.pos.x > 2 { self.pos.x -= 1; }
            crate::input::Tecla::FlechaDerecha   => if self.pos.x < ANCHO - 1 { self.pos.x += 1; }
            _ => {}
        }
    }
}

pub struct Juego {
    jugador: Jugador,
    disparos: VectorDisparos,
    enemigos: [Enemigo; 20],
    num_enemigos: usize,
    direccion_enemigos: i32,
    puntos: u32,
    nave_especial: NaveEspecial, 
    nivel : u32,
    power_up : PowerUp,
                power_up_activo: bool,
            contador_efecto: usize,
            dispararos_enemigos : VectorDisparosEnemigos,
}

impl Juego {
    pub fn new() -> Self {
        let mut juego = Self {
            jugador: Jugador::new(),
            disparos: VectorDisparos::new(),
            enemigos: [Enemigo { pos: Posicion { x: 0, y: 0 }, activo: false }; 20],
            num_enemigos: 0,
            direccion_enemigos: 1,
            puntos: 0,
            nave_especial: NaveEspecial::new(),
            nivel : 1,
            power_up : PowerUp::new(),
                    power_up_activo: false,
        contador_efecto: 0,
      dispararos_enemigos : VectorDisparosEnemigos :: new(),
        
        };
        juego.crear_enemigos();
        juego
    } 
                                                        pub fn velocidad(&self) -> u64 {
                        let base = match self.nivel {
                            1 => 150,
                            2 => 130,
                            3 => 110,
                            4 => 90,
                            _ => 70,
                        };
                        if self.power_up_activo {
                            base / 2
                        } else {
                            base
                        }
                    } 
                
      fn pantalla_nivel(&self) {
    print!("\x1B[2J\x1B[H");
    print!("\x1B[8;25H\x1B[36m");
    print!(" ███╗   ██╗██╗██╗   ██╗███████╗██╗");
    print!("\x1B[9;25H");
    print!(" ████╗  ██║██║██║   ██║██╔════╝██║");
    print!("\x1B[10;25H");
    print!(" ██╔██╗ ██║██║██║   ██║█████╗  ██║");
    print!("\x1B[11;25H");
    print!(" ██║╚██╗██║██║╚██╗ ██╔╝██╔══╝  ██║");
    print!("\x1B[12;25H");
    print!(" ██║ ╚████║██║ ╚████╔╝ ███████╗███████╗");
    print!("\x1B[13;25H");
    print!(" ╚═╝  ╚═══╝╚═╝  ╚═══╝  ╚══════╝╚══════╝");
    print!("\x1B[15;33H\x1B[33m");
    print!("--- NIVEL {} ---", self.nivel);
    print!("\x1B[17;28H\x1B[0m");
    print!("Presiona cualquier tecla para continuar...");
    let _ = std::io::stdout().flush();
    std::thread::sleep(std::time::Duration::from_secs(5));
}            
    fn game_over(&self) {
    print!("\x1B[2J\x1B[H");
    print!("\x1B[10;30H\x1B[31m");
    print!("  ██████╗  █████╗ ███╗   ███╗███████╗");
    print!("\x1B[11;30H");
    print!(" ██╔════╝ ██╔══██╗████╗ ████║██╔════╝");
    print!("\x1B[12;30H");
    print!(" ██║  ███╗███████║██╔████╔██║█████╗  ");
    print!("\x1B[13;30H");
    print!(" ██║   ██║██╔══██║██║╚██╔╝██║██╔══╝  ");
    print!("\x1B[14;30H");
    print!(" ╚██████╔╝██║  ██║██║ ╚═╝ ██║███████╗");
    print!("\x1B[16;30H");
    print!("       OVER\x1B[0m");
    print!("\x1B[18;33H\x1B[33m");
    print!("Puntos finales: {:04}", self.puntos);
    print!("\x1B[20;30H\x1B[0m");
    print!("Presiona Q para salir...");
    let _ = std::io::stdout().flush();
    std::thread::sleep(std::time::Duration::from_secs(3));
    std::process::exit(0);
}
       fn colision_enemigo (&mut self) {
        for i in 0..self.num_enemigos {
            if self.enemigos[i].activo && (
            self.enemigos[i].pos.x == self.jugador.pos.x ||
            self.enemigos[i].pos.x+1 == self.jugador.pos.x ||
            self.enemigos[i].pos.x+2 == self.jugador.pos.x)&&
            self.enemigos[i].pos.y == self.jugador.pos.y {
                self.jugador.vidas -= 1;
                self.crear_enemigos();
                break;
            }
        }
       }                       
                                fn actualizar_efecto(&mut self) {
                                if self.power_up_activo {
                                    self.contador_efecto += 1;
                                    if self.contador_efecto >= 66 {
                                        self.power_up_activo = false;
                                        self.contador_efecto = 0;
                                    }
                                }
                            }                                      
       fn actualizar_power_up (&mut self) {
        if self.power_up.activo == false {
            self.power_up.contador +=1;
            if self.power_up.contador >= 100 {
                self.power_up.activo = true;
                self.power_up.contador = 0;
                self.power_up.pos = Posicion { 
                x: rand::thread_rng().gen_range(2..ANCHO-2), 
                y: ALTO - 2
            };
        }
       } }
           fn colision_bala_nave_especial (&mut self) {
            for i in 0..self.disparos.dimension {
                let d = self.disparos.elementos[i];
                if self.nave_especial.activo && (
                self.nave_especial.pos.x == d.pos.x ||
                self.nave_especial.pos.x +1 == d.pos.x ||
                self.nave_especial.pos.x +2 == d.pos.x) && 
                self.nave_especial.pos.y == d.pos.y {
                    self.nave_especial.activo = false;
                    self.puntos = 0;
                    break;
                }

            }
           }
           fn colision_bala_enemiga_jugador (&mut self) {
            for i in 0..self.dispararos_enemigos.dimension {
                let e = self.dispararos_enemigos.elementos[i];
                if e.pos.y == self.jugador.pos.y && (
                    e.pos.x == self.jugador.pos.x ||
                    e.pos.x  == self.jugador.pos.x + 1 ||
                    e.pos.x == self.jugador.pos.x +2 )  {
                        self.jugador.vidas -= 1;
                        self.puntos = self.puntos.saturating_sub(50);
                    }
            }
           }
                                                              fn colision_power_up(&mut self) {
                                                                let power = self.power_up;
                                                                if power.activo && (
                                                                power.pos.x == self.jugador.pos.x ||
                                                                power.pos.x + 1 == self.jugador.pos.x ||
                                                                power.pos.x + 2 == self.jugador.pos.x) &&
                                                                power.pos.y == self.jugador.pos.y {
                                                                    self.power_up.activo = false;
                                                                    self.power_up_activo = true;
                                                                    self.contador_efecto = 0;
                                                                }
                                                            }
                fn colision_jugador_nave_especial (&mut self) {
                    let nave = self.nave_especial;
                    if self.nave_especial.activo && (
                    nave.pos.x == self.jugador.pos.x ||
                nave.pos.x +1 == self.jugador.pos.x ||
            nave.pos.x +2 == self.jugador.pos.x)&&
                    nave.pos.y == self.jugador.pos.y {
                        self.nave_especial.activo = false;
                        self.jugador.vidas -= 1;
                    }
                }
                                    fn disparar_enemigos(&mut self) {
                        let mut rng = rand::thread_rng();

                        for _ in 0..4 {
                            let indice = rng.gen_range(0..self.num_enemigos);

                            if self.enemigos[indice].activo {
                                self.dispararos_enemigos.add(DisparoEnemigo {
                                    pos: Posicion {
                                        x: self.enemigos[indice].pos.x,
                                        y: self.enemigos[indice].pos.y + 1,
                                    },
                                    direccion: 1,
                                });
                            }
                        }
                        self.dispararos_enemigos.actualizar();
                    }
    fn verificar_colisiones (&mut self) {
        let mut i = 0 ;
        while i < self.disparos.dimension {
            let d = self.disparos.elementos[i];
            let mut hubo_colision = false;
            for j in 0..self.num_enemigos {
                if self.enemigos[j].activo  
                && self.enemigos[j].pos.x == d.pos.x
                && self.enemigos[j].pos.y == d.pos.y  {
                    self.enemigos[j].activo = false ;
                    if self.power_up_activo {
                                self.puntos += 200;
                            } else {
                                self.puntos += 100;
                            }
                                                hubo_colision = true;
                    break ;

                } 
            }
            if hubo_colision {
                for k in i..self.disparos.dimension.saturating_sub(1) {
                    self.disparos.elementos[k] = self.disparos.elementos[k+1];

                }
                self.disparos.dimension -=1;

            }
            else {
                i+=1;
            }
        }
    }

    fn crear_enemigos(&mut self) {
        self.num_enemigos = 0;
        let inicio_x = 10;
        let espaciado = 4;

        for i in 0..8 {
            self.enemigos[self.num_enemigos] = Enemigo {
                pos: Posicion { x: inicio_x + i * espaciado, y: 3 },
                activo: true,
            };
            self.num_enemigos += 1;
        }

        for i in 0..8 {
            self.enemigos[self.num_enemigos] = Enemigo {
                pos: Posicion { x: inicio_x + i * espaciado, y: 6 },
                activo: true,
            };
            self.num_enemigos += 1;
        }
    }

//Actualización en tiempo real    
pub fn actualizar(&mut self) {
        print!("\x1B[2J\x1B[H");
             print!("\x1B[1;1H");
        print! ("╔");
        for _ in 1..ANCHO {
            print!("═");
        }
        print! ("╗");                                                      
                                                                                let mut rng = rand::thread_rng();
                                                                        for _ in 0..20 {
                                                                            let x = rng.gen_range(2..ANCHO-1);
                                                                            let y = rng.gen_range(2..ALTO-1);
                                                                            print!("\x1B[{};{}H\x1B[34m·\x1B[0m", y, x);
                                                                        }
                                            for i in 2..ALTO {
                                        print!("\x1B[{};1H║", i);
                                       print!("\x1B[{};{}H║", i, ANCHO+1);
                                    }
                    print!("\x1B[{};1H", ALTO);
                    print!("╚");
                        for _ in 0..ANCHO-1 {
                            print!("═");
                                        }
                                print!("╝");

        print!("\x1B[2;3H");
                                              
        for i in 0..3 {
            if i < self.jugador.vidas as usize {
                print!("♥");
        }
        else { print!("♡");
    }
        }
        print!("  Puntos: {:04}\x1B[0m", self.puntos);


        // Jugador
       print!("\x1B[{};{}H\x1B[32m /▲\\ \x1B[0m", ALTO - 1, self.jugador.pos.x -1);
       
       //Game_Over
       if self.jugador.vidas == 0 {
        self.game_over();
       }

        // Disparos
        self.disparos.actualizar();
        for i in 0..self.disparos.dim() {
            let d = self.disparos.elementos[i];
            if d.pos.y < ALTO {
            print!("\x1B[{};{}H\x1B[33m|\x1B[0m", d.pos.y + 1, d.pos.x + 1);
            }
        }                     //Power Up
                              if self.power_up.activo {
                                        print!("\x1B[{};{}H\x1B[33m|=|\x1B[0m", self.power_up.pos.y + 1, self.power_up.pos.x + 1);
                                    }
                                            //Contador de Disparos Enemigos 
                        
                                                self.dispararos_enemigos.actualizar();

                                                self.dispararos_enemigos.contador += 1;

                                                if self.dispararos_enemigos.contador >= 60 {
                                                    self.disparar_enemigos();
                                                    self.dispararos_enemigos.contador = 0;
                                                }

                                                // Dibujar las balas
                                                for i in 0..self.dispararos_enemigos.dimension {
                                                    let d = self.dispararos_enemigos.elementos[i];
                                                    print!("\x1B[{};{}H!", d.pos.y + 1, d.pos.x + 1);
                                                }
                                                            //Enemigo Espepcial
                                self.nave_especial.mover();
                    if self.nave_especial.activo {
                        print!("\x1B[{};{}H\x1B[35m[*]\x1B[0m", self.nave_especial.pos.y + 1, self.nave_especial.pos.x + 1);
                    }
        // Enemigos
        self.mover_enemigos();
        for i in 0..self.num_enemigos {
            if self.enemigos[i].activo {
                print!("\x1B[{};{}H☻", self.enemigos[i].pos.y + 1, self.enemigos[i].pos.x + 1);
            }
        }
                            let mut vivo= 0;
                           for i in 0..self.num_enemigos {
                            if self.enemigos[i].activo {
                                vivo+=1;
                            }
                           }
                     if vivo == 0 {
                                    self.nivel += 1;
                                    self.pantalla_nivel();
                                    self.crear_enemigos();
                                    self.direccion_enemigos *= 2;
                                }
                                        self.verificar_colisiones();
        let _ = stdout().flush();
        self.colision_enemigo();
        self.colision_bala_nave_especial();
        self.colision_jugador_nave_especial();
        self.actualizar_power_up();
        self.colision_power_up();
        self.actualizar_efecto();
        self.colision_bala_enemiga_jugador();
    }

    pub fn dibujar(&self) {
        // Vacío — actualizar ya dibuja
    }

    fn mover_enemigos(&mut self) {
        let mut borde = false;

        for i in 0..self.num_enemigos {
            if self.enemigos[i].activo {
                let nueva_x = (self.enemigos[i].pos.x as i32 + self.direccion_enemigos) as usize;
                if nueva_x == 0 || nueva_x >= ANCHO - 2 {
                    borde = true;
                    break;
                }
            }
        }

        if borde {
            self.direccion_enemigos *= -1;
            for i in 0..self.num_enemigos {
                if self.enemigos[i].activo {
                    self.enemigos[i].pos.y += 1;
                }
            }
        } else {
            for i in 0..self.num_enemigos {
                if self.enemigos[i].activo {
                    self.enemigos[i].pos.x = (self.enemigos[i].pos.x as i32 + self.direccion_enemigos) as usize;
                }
            }
        }
    }

    pub fn procesar_tecla(&mut self, tecla: Tecla) {
        match tecla {
            Tecla::FlechaIzquierda | Tecla::FlechaDerecha => {
                self.jugador.mover(tecla);
            }
            Tecla::Espacio => {
                self.disparos.add(Disparo {
                    pos: Posicion { x: self.jugador.pos.x, y: self.jugador.pos.y - 1 },
                    direccion: -1,
                });
            }
            Tecla::Q => {
                crossterm::terminal::disable_raw_mode().ok();
                print!("\n¡Gracias por jugar!\n");
                std::process::exit(0);
            }
            _ => {}
        }
    }
}