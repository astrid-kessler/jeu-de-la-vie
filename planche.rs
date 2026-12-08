pub fn plateau() -> Vec<Vec<char>> {
    let grille : [[char;5];5] = [['.','#','#','.','.'],['#','.','.','#','.'],['.','#','#','.','#'],['.','.','.','#','#'],['#','.','.','.','#']];
    grille.iter().map(|ligne| ligne.to_vec()).collect()
}

pub fn afficher_grille(grille: &[Vec<char>]) {
    for ligne in grille {
        for &case in ligne {print!("{} ", case);}
        println!();}
    println!();
}