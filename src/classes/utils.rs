//importation de module
use std::{error::Error, fs::File};
use csv::ReaderBuilder;
use std::process::{Command, Stdio};
use std::io::Write;

//importation du type point
use crate::classes::point;

pub fn import_data(path: &str)->Result<Vec<point::Point>,Box<dyn Error>>{
    //ouverture du fichier
    //a Ok(),Err()
    println!("{path}");
    //importation du fichier dans file
    let file=File::open(path).expect("Erreur d'ouverture");

    //importation dans un reader
    let mut reader=ReaderBuilder::new()
        //csv sans en tete
        .has_headers(false)
        //limité par des virgules
        .delimiter(b',')
        //chargé depuis file
        .from_reader(file);

    //vecteur temporaire
    let mut plaindata=Vec::new();

    //lecture du resultat
    for result in reader.deserialize(){
        let point: point::Point=result?;
        plaindata.push(point);
    }

    //retour succes
    Ok(plaindata)
}

pub fn plot_data(data:Vec<point::Point>)->Result<(),Box<dyn Error>>{
    //utilisation de gnuplot
    //ouverture de pipe par commande
    let mut gnuplot = Command::new("gnuplot")
        .stdin(Stdio::piped())
        .spawn()?;

    //affectation de l'entree gnuplot par entré du prog
    let stdin = gnuplot
        .stdin
        .as_mut()
        .unwrap();

    //Commandes gnuplot de setup fenetre
    writeln!(stdin, "set terminal qt persist")?;
    writeln!(stdin, "set grid")?;
    writeln!(stdin, "set xlabel 'X'")?;
    writeln!(stdin, "set ylabel 'Y'")?;
    writeln!(stdin, "set xrange [-8:8]")?;
    writeln!(stdin, "set yrange [-8:8]")?;
    writeln!(stdin,"set size ratio -1")?;
    writeln!(stdin, "set title 'Data'")?;
    writeln!(stdin, "set xzeroaxis")?;
    writeln!(stdin, "set yzeroaxis")?;

    //commande de traçage des points
    writeln!(stdin,"plot '-' with points pointtype 7 pointsize 1")?;
    for point in data{
        writeln!(stdin,"{} {}",point.get_x(),point.get_y())?;
    };

    //fin
    writeln!(stdin, "pause -1")?;
    gnuplot.wait()?;
    Ok(())
}