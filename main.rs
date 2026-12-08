mod planche;
mod apres;

use crate::planche::afficher_grille;
use crate::planche::plateau;
use crate::apres::ap;

fn main() {
    let mut grille = plateau();

    println!("État initial :");
    afficher_grille(&grille);

    for b in 1..=100 {
        grille = ap(&grille);
        println!("Étape {} :", b);
        afficher_grille(&grille);}
}