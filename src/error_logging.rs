pub mod throw_err {
    pub fn undefined_variable(item: String) -> ! {
        panic!(
            "Variable {item} has not been instantiated properly or at all.\nPlease Initialize the variable."
        );
    }
}
