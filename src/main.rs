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

const MAXIMUM:i32=100;
#[test]
fn constant(){
   const MINIMUM:i32=0;
   println!("{}{}",MINIMUM,MAXIMUM); 
}
#[test]
fn variable_scope(){
    let name:&str="aji";
   {//inner scope
    let second_name:&str="nahyu";
        println!("hello {}",name);    
   } 
//    println!("no {}",second_name);
}
#[test]
fn stack_heap(){
 fn_a();
 fn_b();
}
fn fn_a(){
    let a:i32=10;
    let b=String::from("jaka");
    println!("{}{}",a,b);
}
fn fn_b(){
    let a:i32=10;
    let b=String::from("budi");
    println!("{}{}",a,b);
}
#[test]
fn clone(){
    // data di stack data akan dicopy
    // data di heap data akan onwership akan di berikan
    let name=String::from("eko");
    let name2=name.clone();
    // data clone berat karena dia membuat data yang sama 
    println!("{} {}",name,name2);
}

#[test]
fn if_expression(){
    let value=80;
    if value >=75{
        println!("jackpot");
    }else{
        println!("belum lulus coba lagi");
    }
}
#[test]
fn looping(){
    let mut counter=0;
    loop {//tidak akan berhenti loop 
        counter+=1;
        if counter>10{
            break;
        }else if counter%2==0{
            continue;
        }
        println!("counter {}",counter);
    }
}

#[test]
fn loop_return_value(){
 let mut counter=0;
 let result=loop {//tidak akan berhenti loop 
        counter+=1;
        if counter>10{
            break counter*2;
        }
    };
    println!("result {}",result);
}
//loop label
#[test]
fn label_loop(){
    let mut number=0;
    'outer:loop{
        let mut i=1;
        loop{
            if number>10{
                break 'outer;
            }
            println!("{} x {}={}",number,i,number*i);
            i+=1;
            if i>10{
                break;
            }
        }
        number+=1;
    }
}

#[test]
fn whileloop(){
    let mut counter=0;
    while counter<=10{
        if counter%2==0{
            println!("counter {}",counter);
        }
        counter+=1;
    }
}
#[test]
fn forloop(){
    let array:[&str;5]=["a","b","c","d","e"];
    
    for value in array{
        println!("value {}",value)
    }
}
#[test]
fn forloopRange(){
    let array:[&str;5]=["a","b","c","d","e"];
    let range=0..5;//0 sampai 4 range exlusive tidak diambil
    println!("start {}",range.start);
    println!("end {}",range.end);
    for value in range{
        println!("value {}",array[value])
    }
}
#[test]
fn forloopRange_inclusive(){
    let array:[&str;5]=["a","b","c","d","e"];
    let range_enclusive=0..=4;//0 sampai 4 range enclusive  tidak diambil
    println!("start in {}",range_enclusive.start());
    println!("end {} in",range_enclusive.end());
    for value in range_enclusive{
        println!("value {}",array[value])
    }
}



fn sayhello(name:&str){
    println!("hello {}",name);
}
#[test]
fn say_someting(){
    sayhello("joko");
}
fn factorial(n:u32)->u32{
    if n <=1{
        return 1;
    }
    return n*factorial(n-1);
}
#[test]
fn returnfn(){
    let faktorial=factorial(5);
    println!("result faktorial {} ",faktorial);
}
fn print_rec(name:&str,times:u32){
    //u unsigned tidak boleh negative
    if times==0{
        return;
    }else{
        println!("teks {}",name)
    }
    print_rec(name, times-1);
}
#[test]
fn print_recursive(){
    // ini adalah dokumentasi doc
    print_rec("alya",12);
}
fn print_number(number:i32){
    println!("number : {}",number);
}
fn hi(name:String){
    println!("hi : {}",name);
}
#[test]
fn test_hi(){
    let number=10;//ada di stack dan dicopy datanya tidak ada transfer ownership
    print_number(number);
    println!("number : {}",number);
    let name=String::from("epo");
    hi(name);// ada di stack dan datanya akan ditransfer ownership
    // println!("number : {}",name);
}


fn fullname(first_name:&String,last_name:&String)->String{
   return format!("{} {}",first_name,last_name);
}
#[test]
fn test_fullname(){
 // ? reference itu meminjam atau borrowing
    let first=String::from("jaka");
    let last=String::from("kendil");
    let fullname=fullname(&first, &last);
    println!("{}",first);
    println!("{}",last);
    println!("{}",fullname);
}

fn change_value(value:&mut String){
    // value.push_str("test");
    //kalau pinjam dilarang memodifikasi data kalau mau bisa pakai mut reference
    value.push_str("namae")
}
#[test]
fn testing_change(){
    let mut value=String::from("jaka");
    let testing=&mut value;
    change_value(testing);
    change_value(testing);
    change_value(testing);
    change_value(testing);
    println!("{}",value);
}

fn get_full_name(first_name:&String,last_name:&String)->String{
    //lifetime keburu hilang karena dangling pointer solusinya langsung kembalikan valuenya aja
    //lifetime hanya ada di 1 scope lalu hilang
    let name=format!("{} {}",first_name,last_name);
    return name;
}
#[test]
fn test_get_fullname(){
    let first_name=String::from("jaka");
    let last_name=String::from("kendil");
    let name=get_full_name(&first_name, &last_name);
    println!("{}",name);
}

#[test]
fn slice_reference(){
    let array:[i32;10]=[1,2,3,4,5,6,7,8,9,10];
    let slice1:&[i32]=&array[..];
    println!("{:?}",slice1);
    let slice2:&[i32]=&array[0..5];//0 sampai 5-1
    println!("{:?}",slice2);
    let slice3:&[i32]=&array[5..];//nomor indexs 5 sampai akhir
    println!("{:?}",slice3);
}

#[test]
fn string_slice(){
    let name:String=String::from("jaka kendil kaniawan");
    let firstname:&str=&name[0..4];
    println!("{}",firstname);
    let lastname:&str=&name[14..];
    println!("{}",lastname);
}
//struct pakai hurufbesar dan huruf kecil
struct Person{
    first_name:String,
    middle_name:String,
    last_name:String,
    age:u8,
}
fn print_person(person:&Person){
    println!("first name: {}",person.first_name);
    println!("middle name: {}",person.middle_name);
    println!("last name: {}",person.last_name);
    println!("age: {}",person.age);
}
#[test]
fn print_struct_person(){
    let first_name=String::from("joko");
    let last_name=String::from("kendil");
    let jaka:Person=Person{
        first_name:first_name ,
        middle_name:String::from("kendil"),
        last_name,//ownership berpindah ke sini
        age:12
    };
    let person2=Person{
        first_name:jaka.first_name.clone(),
        middle_name:jaka.middle_name.clone(),
        last_name:jaka.last_name.clone(),
        ..jaka
    };//instance sudah dipindah, otomatis diownership pindah ke sini solusinya di clone atau pakai string slice
    println!("person2 lastname {}",person2.last_name);
    print_person(&jaka);
}
//struct  tuple
struct geo(f64,f64);
#[test]
fn tupple_struct(){
    let geolocation:geo=geo(-64.000,23.000);
    println!("lat {}",geolocation.0);
    println!("long {}",geolocation.1);
}
struct Nothing;
#[test]
fn test_nothing(){
    let _nothing1:Nothing=Nothing;
    let _nothing2: Nothing = Nothing{};
}
//method menempel di struct enum dst

struct Human{
    name:String,
    age:u64
}
impl Human{
    fn say_hello(&self,name:&str){
        println!("hello {} my name is {} i am {} years old",name,self.name,self.age);
    }
}
#[test]
fn struct_method(){
    let joko:Human=Human{
        age:21,
        name:String::from("joko")
    };
    joko.say_hello("eko");
}
//4:08)
// cargo test nama_fn -- --exact --nocapture 