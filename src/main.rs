//utilisation des modules classes
mod classes;

//utilisation des fonctions utils
use crate::classes::utils::plot_data;
use crate::classes::utils::import_data;

fn main() {
    //vecteur de données
    let mut datapts:Vec<classes::point::Point> =Vec::new();
    
    //importation des données dans le vecteur
    match import_data("data/points.csv") {
        Ok(value)=>{
            for point in value{
                datapts.push(point);
            }
        },
        Err(_)=>println!("Erreur d'importation")
    }

    //affichage
    match plot_data(datapts) {
        Ok(_)=>println!("Tracage des points réussie"),
        Err(_)=>println!("Tracage echoué"),
    }

}
