fn highest_number(list: &[i32]) -> &i32{

    let mut largest = &list[0];

    for item in list{
        if item > largest{
            largest = item;
        }
    };

    largest

}



fn main(){

    let number_list = vec![10,55,90908,100,22,56];

    let _number = highest_number(&number_list);

    println!("The highest number in the list is {_number}.");

}