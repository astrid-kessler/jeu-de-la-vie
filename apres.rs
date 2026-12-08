

pub fn voisins(grille: &[Vec<char>], i : usize, j : usize) -> Vec<char> {
    if (1..3).contains(&i) && (1..3).contains(&j) {let neighbors : [char;8] = [grille[i-1][j-1], grille[i-1][j], grille[i-1][j+1], grille[i][j+1], grille[i+1][j+1], grille [i+1][j], grille[i+1][j-1], grille[i][j-1]];neighbors.to_vec()}
    else if i==0 && j==0 {let neighbors : [char;3] = [grille[i][j+1], grille[i+1][j+1], grille[i+1][j]]; neighbors.to_vec()}
    else if i==4 && j==0 {let neighbors : [char;3] = [grille[i-1][j], grille[i-1][j+1], grille[i][j+1]]; neighbors.to_vec()}
    else if i==4 && j==4 {let neighbors : [char;3] = [grille[i-1][j], grille[i-1][j-1], grille[i][j-1]]; neighbors.to_vec()}
    else if i==0 && j==4 {let neighbors : [char;3] = [grille[i][j-1], grille[i+1][j-1], grille[i+1][j]]; neighbors.to_vec()}
    else if i==0 && (1..3).contains(&j) {let neighbors : [char;5] = [grille[i][j-1], grille[i+1][j-1], grille[i+1][j], grille[i+1][j+1], grille[i][j+1]]; neighbors.to_vec()}
    else if i==4 && (1..3).contains(&j) {let neighbors : [char;5] = [grille[i][j-1], grille[i-1][j-1], grille[i-1][j], grille[i-1][j+1], grille[i][j+1]]; neighbors.to_vec()}
    else if (1..3).contains(&i) && j==0 {let neighbors : [char;5] = [grille[i-1][j], grille[i-1][j+1], grille[i][j+1], grille[i+1][j+1], grille[i+1][j]]; neighbors.to_vec()}
    else if (1..3).contains(&i) && j==4 {let neighbors : [char;5] = [grille[i-1][j], grille[i-1][j-1], grille[i][j-1], grille[i+1][j-1], grille[i+1][j]]; neighbors.to_vec()}
    else {Vec::new()}
}

pub fn nombre_vivants(grille: &[Vec<char>], i : usize, j : usize) ->  usize {
    voisins(grille, i, j).iter().filter(|&&n| n=='.').count()
}

pub fn ap(grille: &[Vec<char>]) -> Vec<Vec<char>> {
    let mut grille_ap = grille.to_vec();
    for i in 0..4 { for j in 0..4 {let vivants = nombre_vivants(grille, i, j);
        if vivants == 3 && grille[i][j]=='#' {grille_ap[i][j]='.';}
        else if vivants!=2 && vivants!=2 && grille[i][j]=='.' {grille_ap[i][j]='#';}}}
    grille_ap
}



