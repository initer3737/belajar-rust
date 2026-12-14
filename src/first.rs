use crate::third::sayHello as sayhellothird;
pub fn sayHello(name:String){
        println!("hello from first module ,{}",name);
}

pub fn hi(){
    println!("hi");
    sayhellothird(String::from("hello third from first module"));
}

pub mod second{
    pub mod thirdo{
        pub fn sayHello(){
            super::super::sayHello(String::from("helloween"))
        }
    }
}