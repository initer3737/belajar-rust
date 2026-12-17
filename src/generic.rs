//  use crates::
use crate::traitdo::TraitCanSayGoodBye;
// TraitCanSayGoodBye
// ? default generic 
struct Point<T=i32>{
    x:T,
    y:T
}


// ? generic di method
impl<T> Point<T>{
    fn get_x(&self)->&T{
        return &self.x;
    }
    fn get_y(&self)->&T{
        return &self.y;
    }
}
#[test]
fn test_generic_method(){
    let point=Point{
        x:10,
        y:12
    };
    println!("{}",point.get_x());
}

trait TraitGetValue<T>{
    fn getValue(&self)->&T;
}

impl<T> TraitGetValue<T> for Point<T>{
    fn getValue(&self)->&T {
        return &self.x;
    }
}


#[test]
fn generic(){
    let integer:Point<i32>=Point::<i32>{
        x:12,
        y:13,
    };
    let float:Point<f64>=Point::<f64>{
        x:12.0,
        y:13.9,
    };
    println!("{}",integer.x);
}

enum Value<T>{
    NONE,
    VALUE(T)
}

#[test]
fn test_enum(){
    let value=Value::<i32>::VALUE(10);
    match value{
        Value::NONE=>{
            println!("none");
        }
        Value::VALUE(value)=>{
            println!("value {}",value);
        }
    }
}


// ? type bound with where clause
// ? default generic
struct Hi<T=StructHello> where T:TraitCanSayGoodBye{
    value:T
}

struct StructHello{
    name:String
}

impl TraitCanSayGoodBye for StructHello{
    fn sayGoodByeTo(&self,name:&str)->String {
        return format!("my name is {} good bye {}",self.name,name); 
    }
}
#[test]
fn test_generic_bound_with_trait(){
    let hi =Hi::<StructHello>{
        value:StructHello {  
            name:String::from("jaka"),
        }
    };
    println!("my name is {}",hi.value.name);
}

// ? generic in fn
fn min<T:PartialOrd>(value1:T,value2:T)->T{
    if value1<value2{
        return value1
    }else{
        return value2
    }
}
#[test]
fn generic_in_fn(){
    let result=min::<i32>(10,20);
}

// ? default generic type

