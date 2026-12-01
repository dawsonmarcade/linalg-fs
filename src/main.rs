

struct Matrix{
    zeroes: (row, cols)
    
}
impl Matrix{
    fn get(row_total: i32) -> Self{
        
        let indx = Self::row() * row_total + Self::cols();
        indx
    }
}
fn main() {


    let result = test_vectors();
    println!("{:?}", result)
}