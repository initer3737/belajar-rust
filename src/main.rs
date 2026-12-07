fn main() {
    println!("Hello, world!");
}

#[test]
fn hello(){
    println!("hello testing");
}

#[test]
fn variable(){
    // variable immutable
    let name="jaka";
    // variable mmutable
    /**
     * multiple comments
     */
    let mut namae="lumberjack";
    namae="waifu gua wangy-wangy coy";
    println!("hello {}",name);
    println!("waifu {}",namae);
    let shadow="shadow1";
    println!("{}",shadow);
    let shadow="shadow2";
    println!("{}",shadow);
}  

#[test]
fn data_type(){
    //scalar merepresentasikan single value int,float,boolean,char
    //compount type merepresentasikan beberapa value  tuple dan array    
    // array kumpulan data yamg harus type data sama
    //tupple beberapa data yang bisa berbeda type
    //rust bisa otomatis mendeteksi type data 
    let age:i32=20;
    println!("umur {}",age);
}

#[test]
fn usize(){
    //konversi type data
    let a:i8=10;
    let b:i32=10;
    let c:i32=a as i32;
    println!("{}",c);
}
#[test]
fn convertion(){
    //konversi type data
    //jika terjadi integer overflow maka dia akan jadi 0
    let a:i8=10;
    let b:i32=10;
    let c:i32=a as i32;
    println!("i 32 bit {}",c);
}

#[test]
fn numerik_operator(){
    //sama dengan js
    //
    let a:i8=10;
    let b:i32=10;
    let c:i32=(a as i32) *b;
    println!("{}",c);
    // boolean
    let is_admin:bool=true;
    println!("{}",is_admin);
    let is_mature=false;
    let masuk=is_admin&&is_mature;
    //operator boolean *=&& || !
    println!("hasilnya {}",masuk);
    let _char_a='a';
}
// compound
#[test]
fn datas_compound(){
    //tupple
    let mut data:(i32,f64,bool)=(10,10.5,true);
    let first=data.0;
    let second=data.1;

    println!("{:?}",data);
    //destructuring
    data.0=23;
    let (a,b,_)=data;
}

// tupple kosong dinamakan unit
#[test]
fn unit1(){
    let nilai:()=();
    println!("{:?}",nilai);
    let nilai2=();
    println!("{:?}",nilai2);
    let arraydata:[i32;5]=[1,2,3,4,5];
    println!("data array {:?}",arraydata);
    let a=arraydata[0];
    println!("{}",a);
    let mut exp:[i32;5]=[1,2,3,4,5];
     exp[0]=50;
     println!("{:?}",exp);
    let length:usize=exp.len();
     println!("jumlah data array {}",length);
}

#[test]
fn matriks(){
    let matriks:[[i32;3];2]=[
        [1,2,3],
        [4,5,6]
    ];
    println!("matriks {:?}",matriks);
}
