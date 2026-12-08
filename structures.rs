extern crate rand;
use rand::random;

pub struct Plateau {
    pub points_vivants: Vec<[i32;2]>, //pour être efficace, on va faire un ordre lexicographique sur les coordonées
    pub compteur: u32,
    size_max: u32
}

impl Plateau {

    pub fn init_plateau(start:Vec<[i32;2]>,smax:u32) -> Plateau {
        //je suppose que tout les elts du vec
        let mut p: Plateau = Plateau {
            points_vivants: start,
            compteur: 0,
            size_max: smax
        };

        p
    }

    pub fn config_aleatoire(&self,nb:u32,startzone:i32) -> Vec<[i32;2]> {
        //genere un nb de pts
        let mut out:Vec<[i32;2]> = Vec::new();
        for i in 0..nb {
            println!("{}",i);
            let x:i32 = rand::random_range((-startzone)..startzone) as i32;
            let y:i32 = rand::random_range((-startzone)..startzone) as i32;
            out.push([x,y])
        }

        out
    }

}