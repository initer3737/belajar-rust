trait Speakable {
    fn speak(&self, sound: String)->String {
        return format!("{}", sound);
    }
}

trait CanMove {
    fn can_move(&self, what: String)->String {
        return format!("{}", what);
    }
}

trait Human: CanMove + Speakable {
    fn aisatsu(&self, sapaan: &str, name: &str) {
        let speak1=self.speak(String::from("human"));
        let can_move=self.can_move(String::from("leg"));
        println!("hi my name is {}, u can call me {} ican speak like {} and i can move my {}",name,sapaan,speak1,can_move);
    }
}

struct Faikal {
    name: String,
}

// Implementasikan supertrait terlebih dahulu
impl Speakable for Faikal {}
impl CanMove for Faikal {}

// Baru implementasikan trait Human untuk Faikal
impl Human for Faikal {}


pub fn super_trait_test() {
    // Inisialisasi lewat struct Faikal (bukan trait Human)
    let faikal = Faikal {
        name: String::from("Fazalitsa"),
    };

    faikal.aisatsu("Halo!",&faikal.name);
    println!("Nama di struct: {}", faikal.name);
}