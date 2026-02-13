use std::fmt;

enum Language{
    C,
    Cplusplus,
    CSharp,
    Golang,
    Java,
    JavaScript,
    Kotlin,
    PHP,
    Python,
    Ruby,
    Rust,
    Swift,
    TypeScript
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result{
        let s = match self{
            Language::C => "C",
            Language::Cplusplus => "C++",
            Language::CSharp => "C#",
            Language::Golang => "Go",
            Language::Java => "Java",
            Language::JavaScript => "JavaScript",
            Language::Kotlin => "Kotlin",
            Language::PHP => "PHP",
            Language::Python => "Python",
            Language::Ruby => "Ruby",
            Language::Rust => "Rust",
            Language::Swift => "Swift",
            Language::TypeScript => "TypeScript",
        };
        write!(f, "{}", s)
    }
    
}


fn main() {
    println!("Hello, world!");
    println!("Linguagem: {}", Language::Cplusplus);
}
