#[macro_export]
macro_rules! printf 
{
    ( $($arg:tt)*) => 
    {
        print!($($arg)*);
        std::io::stdout().flush().expect("Flush failed :(");
    };
}
