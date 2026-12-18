// ? import operator aritamatika
use core::{cmp::Ordering, ops::Add};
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
// ? eq memberi dukungan operator sama dengan dan tidak sama dengan == !=
impl PartialEq for Apple{
    fn eq(&self, other: &Self) -> bool {
        self.qty==other.qty
    }
}
// ? ini untuk dukungan operator > < <= >=
impl PartialOrd for Apple{
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        // self.qty.partial_cmp(&other.qty)
        if self.qty < other.qty{
            Some(Ordering::Less)
        }else if self.qty>other.qty{
            Some(Ordering::Greater)
        }else{
            Some(Ordering::Equal)
        }
    }
}

#[test]
fn test_comparing(){
    let apple1=Apple{qty:12};
    let apple2=Apple{qty:15};
    println!("app1==app2 {}",apple1==apple2);
    println!("app1<=app2 {}",apple1<=apple2);
    println!("app1>=app2 {}",apple1>=apple2);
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