#[test]
fn test_dangling_references(){
    let r:&i32;
    {
        let x=5;
        // ? variable x hanya hidup di dalam block
        // r=&x; // ? error
    }
    r=&40;
    println!("{}",r);
}

// ? lifetime anotation
fn longest<'a>(val1:&'a str,val2: &'a str)-> &'a str{
    if val1.len()>val2.len(){
        val1
    }else{
        val2
    }
}

 #[test]
 fn test_lifetime_anotation(){
    let val1="eko";
    let val2="kurniawan";
    let result=longest(val1,val2);
    println!("result {}",result);
 }

 #[test]
 fn test_lifetime_dangling_references(){
    let val1=String::from("eko");
    let result="jaki chan";//=longest(val1,val2);
    // println!("result {}",result);
    {
        let val2=String::from("kurniawan");// ? error life time hanya sampai block scope ini
        // result=longest(val1.as_str(),val2.as_str())
    }
    println!("dangling {}",result);
 }

 