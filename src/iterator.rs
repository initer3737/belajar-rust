
#[test]
fn test_iterator(){
    let array:[i32;5]=[1,2,3,4,5];
    let mut iterator=array.iter();
    while let Some(value)=iterator.next(){
        println!("while {}",value);
    }
    for val in iterator{
        println!("for {}",val);
    }
}

#[test]
fn test_iterator_method(){
    let vector:Vec<i32>=vec![1,2,3,4,5,6,7,8,9,10];
    println!("{:?}",vector);
    let sum:i32=vector.iter().sum();
    println!("sum {}",sum);
    let count:usize=vector.iter().count();
    println!("count {}",count);
    let doubled:Vec<i32>=vector.iter().map(|x|x*2).collect();
    println!("{:?} ",doubled);
    // ? * digunakan untuk apa
 let odd: Vec<&i32> = vector.iter().filter(|x| *x % 2 != 0).collect();
    println!("{:?}", odd);
}

fn connect_database(host:Option<String>){
    match host{
        Some(host)=>{
            println!("connecting to database at {}",host);
        }
        None=>{
            panic!("no database found");
        }
    }
}

#[test]
fn test_database_connect(){
    // connect_database(None); unrecoverable error
    connect_database(Some( String::from("localhost")));
}

fn connect_cache(host:Option<String>)->Result<String,String>{
    match host{
        None=>{
            return Err(String::from("no cache host provided"));
        },
        Some(host)=>{
            return Ok(host);
        }

    }
}

fn connect_email(host:Option<String>)->Result<String,String>{
    match host{
        None=>{
            return Err(String::from("no email host provided"));
        },
        Some(host)=>{
            return Ok(host);
        }

    }
}
fn connect_application(host:Option<String>)->Result<String,String>{
    connect_cache(host.clone())?; // ? kembalikan sebagai Result kalau error
    connect_email(host.clone())?;
    return Ok("everything is okay".to_string());
    // let connect_cache=connect_cache(host.clone());
    // match connect_cache{
    //     Err(err)=>{
    //         return Err( 
    //             format!("no aplication host provided {}",err)
    //         );
    //     },
    //     Ok(host)=>{
    //         return Ok(host);
    //     }

    // }
}

#[test]
fn test_app_err(){
    let result=connect_application(Some("localhost".to_string()));
    match result{
        Ok(host)=>{println!("success connect with message : {}",host)}
        Err(host)=>{println!("err connect with message : {}",host)}
    }
}
#[test]
fn test_recoverable_err(){
    let cache=connect_cache(None);
    match cache{
        // ? enum
        Ok(host)=>{
            println!("{}",host);
        }
        Err(err)=>{
            println!("{}",err);
        }

    }
}