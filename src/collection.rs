
// ? data vector disimpan di heap
#[test]
fn test_vector(){
    let mut names:Vec<String>=Vec::<String>::new();
    names.push(String::from("jaka"));
    names.push(String::from("kendil"));
    names.push(String::from("sasuno"));
    for name in &names{ // ? tambahkan reference di iterasi for loop agar kepemilikannya tidak di transfer di for loop ini
        println!("name is {}",name);
    }
    // println!("{:?}",names);
    println!("{:?}",&names);
    // ? error karena dia disimpan dalam heap dan otomatis datanya ditransfer ownershipnya ke for loop jika for loop tidak menjadikan variable names sebagai reference maka akan terjadi transfer ownership, lalu datanya dihapus setelah selesai dijalankan kalau array dia disimpan dalam stack jadi tidak ada ownershipnya, ownership hanya ada di heap aja, kalau tidak mau hilang maka gunakkan & reference agar datanya utuh dan tidak dipindahkan ownershipnya
}

// ? vecdeque
// ? pelajari tentang algoritma struktur data seperti stack deeque que
// ? vec deque disimpan dalam heap
// use std::collection;
use std::collections::{VecDeque,LinkedList,HashMap,BTreeMap,HashSet,BTreeSet};
#[test]
fn vec_deque(){
    let mut names:VecDeque<&str>=VecDeque::new();
    names.push_back("jaka");
    names.push_back("kendil");
    names.push_front("kumon gakuin");
    for name in &names{
        println!("my name is {}",name);
    }
}

#[test]
fn linked_list(){
    let mut names:LinkedList<String>=LinkedList::<String>::new();
    names.push_back(String::from("jaka"));
    names.push_back(String::from("kendil"));
    names.push_front(String::from("gakuin shakila"));
    for name in &names{
        println!("my name is {}",name);
    }
}

#[test]
fn test_hash_map(){
    // ? hashmap kencang karena tidak diurutkan
    let mut map:HashMap<String,String>=HashMap::new();
   map.insert(String::from("name"),String::from("jakadowitsa")); 
   map.insert(String::from("age"),String::from("20"));
   let name=map.get("name");
   let age=map.get("age");
println!("my name is {} iam {} years old",name.unwrap(),age.unwrap());
    // ? unwrap untuk mengambil nilai asli didalam bungkus option(Some(...)) atau result(ok(...))
    for data in &map {// ? data return tupple
        println!("hasmap {:?}",data);
    }
}

#[test]// ? balance tree map datanya diurutkan berdasar key bukan value, kalau hashmap tidak diurutkan, btree berjalan di 0(log n) karena dia perlu menjaga urutan pohon
fn test_b_tree_map(){
   let mut map:BTreeMap<String,String>=BTreeMap::new();
   map.insert(String::from("name"),String::from("jakadowitsa")); 
   map.insert(String::from("age"),String::from("20"));
   map.insert(String::from("country"),String::from("malaysia"));
   let name=map.get("name");
   let age=map.get("age");
   let country=map.get("country");
println!("my name is {} iam {} years old iam from {}",name.unwrap(),age.unwrap(),country.unwrap());
    // for (k,v) in &map {
    for data in &map {
        // println!("btree key {} : value {}",k,v);
        // ?  data adalah tupple dan bisa di destructuring
        println!("{:?}",data);
    }
}
// ? siapakah yang diurutkan dan siapa yang lebih cepat karena data tidak diurutkan

#[test]
fn test_hash_set(){
    // ? tidak berurutan dan acak
    let mut set:HashSet<String>=HashSet::new();
    set.insert(String::from("jaka"));
    set.insert(String::from("jaka"));
    set.insert(String::from("budi"));
    set.insert(String::from("kinoko abe"));
    for value in set{
        println!("{}",value);
    }
}

#[test]
fn test_btree_set(){
 // ? berurutan sesuai abjad
    let mut set:BTreeSet<String>=BTreeSet::new();
    set.insert(String::from("jaka"));
    set.insert(String::from("jaka"));
    set.insert(String::from("budi"));
    set.insert(String::from("abe"));
    for value in set{
        println!("{}",value);
    }
}