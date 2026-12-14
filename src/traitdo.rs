/// ? trait sebagai parameter

pub trait TraitCanSayHello{
    fn say(&self)->String;
    fn sayHelloTo(&self,name:&str)->String;
    // ? kalau tidak ada &self di param ,dinamakan associated function (serupa static method di bahasa lain)
    fn hello_world(&self)->String{
        return String::from("hello world");
    }
}
pub trait TraitCanSayGoodBye{
    fn sayGoodByeTo(&self,name:&str)->String;
}

type TFirstName=String;
pub struct Person{
    pub firstname:TFirstName
}
impl TraitCanSayHello for Person{
    fn say(&self)->String{
        return format!("hi {}",self.firstname);
    }
    fn sayHelloTo(&self,name:&str)->String{
        let name=format!("hello {} my name is {}",name,self.firstname);
        return name;
    }
}

impl TraitCanSayGoodBye for Person{
    fn sayGoodByeTo(&self,name:&str)->String {
        let saygoodbye=format!("good bye {} from {}",self.firstname,name);
        return saygoodbye;
    }
    
}

pub fn trait_as_argument(value:&(impl TraitCanSayHello+TraitCanSayGoodBye) ){
    let res=value.sayHelloTo("trait as argument!!");
    println!("{}",res);
    let res2=value.sayGoodByeTo("trait as argument good bye!!");
    println!("{}",res2);
}

struct SimplePErson{
    name:String
}
impl TraitCanSayGoodBye for SimplePErson{
 fn sayGoodByeTo(&self,name:&str)->String {
    let name=format!("hello {} and good by {}",self.name,name);
     return name;
 }
}



pub fn trait_as_return_value(name:String)->impl TraitCanSayGoodBye{
    return SimplePErson{name};

}

trait msg1{
    fn msg1(&self);
}
trait msg2{
    fn msg1(&self);
}

struct PersonMsg{
    name:String
}

impl msg1 for PersonMsg{
    fn msg1(&self) {
        let msg=format!("message 1 user {}",self.name);
        println!("{}",msg);
    }
}

impl msg2 for PersonMsg{
    fn msg1(&self) {
        let msg=format!("message 2 user {}",self.name);
        println!("{}",msg);
    }
}

pub fn identik(){
    let pesan1=PersonMsg{
        name:String::from("jaka")
    };
    msg1::msg1(&pesan1);
    let pesan2=PersonMsg{
        name:String::from("joko")
    };
    msg2::msg1(&pesan2);
    // PersonMsg::msg1(&self);//::msg1(&pesan2);//::msg1(&pesan2);

}



struct Orang{
    first_name:String,
    middle_name:String,
    last_name:String,
    age:u8,
}
impl Orang{
    fn say_hello(&self,name:&str){
        println!("hello {}, my name is {}",name,self.first_name);
    }
}
trait CanSayHello {
    fn hello(&self) -> String {
        String::from("Hello")
    }
    fn say_hello(&self) -> String;
    fn say_hello_to(&self, name: &str) -> String;
}
impl CanSayHello for Orang{
    fn say_hello(&self) -> String {
        return format!("hello, my name is {}",self.first_name);
    }
    fn say_hello_to(&self, name: &str) -> String {
        format!("hello {} my name is {}",name,self.first_name)
    }
}
#[test]
pub fn reference_as_argument(){
    let person = Orang {
        first_name: String::from("Eko"),
        middle_name: String::from("Eko"),
        last_name: String::from("Eko"),
        age: 20,
    };

    // ? refer to trait
    CanSayHello::say_hello(&person);
    // ? refer to struct impl
    Orang::say_hello(&person, "Budi");
}

// ? menit ke https://www.youtube.com/watch?v=FkASrE05VY4&t=14922s
// ? menit ke  06:31