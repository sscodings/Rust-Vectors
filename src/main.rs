enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
}

impl SpreadsheetCell{
    fn display(&self){
        match self{
            SpreadsheetCell::Int(i)=>println!("{i}"),
            SpreadsheetCell::Float(f)=>println!("{f}"),
            SpreadsheetCell::Text(t)=>println!("{t}"),
        }
    }
}

fn main(){
    let mut row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];

    row.push(SpreadsheetCell::Int(42));
    row.push(SpreadsheetCell::Text(String::from("green")));

    for cell in &row{
        cell.display();
    }
}