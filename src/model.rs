
    // ? module untuk merapikan kode [program]
    use crate::first::sayHello;// ? crate mengacu ke main.rs
pub struct User{
    pub first_name:String
}
impl User{
    // ? by default priavte pambahkan pub untuk bisa diaksews di file lain
    pub fn SayHi(&self,name:String){
        println!("hi {} my name is {}",self.first_name,name);
        sayHello( String::from("jaka"));
    }
}
