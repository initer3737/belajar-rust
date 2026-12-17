// ? import operator aritamatika
use core::ops::Add;
struct Apple{
    qty:i32
}

impl Add for Apple{
    type Output=Apple;
    fn add(self,rhs:Self)->Self::Output{
        Apple{
            qty:self.qty+rhs.qty
        }
    }
}

#[test]
fn testing_overloading_add(){
    let apple1=Apple{
        qty:12
    };
    let apple2=Apple{
        qty:12
    };
    let apple3=apple1+apple2;
    println!("my apple is {}",apple3.qty);
}