use serde::Deserialize;

#[derive(Clone,Debug,Deserialize)]
//objet point
pub struct Point{
    x: i8,
    y:i8
}

//implémentation de méthode
impl Point{
    pub fn _new(new_x:i8,new_y: i8)->Point{
        Point { x: new_x, y: new_y }
    }

    pub fn get_x(&self)->i8{
        self.x
    }

    pub fn get_y(&self)->i8{
        self.y
    }

    pub fn _show(&self){
        println!("({:?},{:?})",self.x,self.y);
    }
}

//implémentation de destructeur
impl Drop for Point{
    fn drop(&mut self) {
    }
}