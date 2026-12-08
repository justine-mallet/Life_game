use random::*;

pub struct Plateau {
    pub taille: u32,
    pub carte: Vec<Vec<bool>>,
    pub compteur: u32
}

pub fn init_plateau(size:u32, start:Vec<Vec<bool>>) -> Plateau {
    assert!(size == (start.len() as u32));
    assert!(size == (start[0].len() as u32)); //il faudrait vérifier chaque ligne - je vais supposer que je el fais pas trop bêtement
    let mut p: Plateau = Plateau {
        taille: size,
        carte: start,
        compteur: 0 
    };

    p
}

fn config_aleatoire(s:u32) -> Vec<Vec<bool>> {
    let out:Vec<Vec<bool>> = Vec::new();
    for i in 0..s {
        println!("{}",i);
        let temp:Vec<bool> = Vec::new();
        for _ in 0..s {
            let r:u32 = random();
            temp.push(random::rand % 2 == 0);
        }
        out.push(temp);
    }
    out
}