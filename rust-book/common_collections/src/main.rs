use dialoguer::{Input,Select};
use std::error::Error;
use exercises::Company;

fn add_employee_menu(company: &Company) -> Result<(), Box<dyn Error>> {
    loop {
        let name: String = Input::new()
            .with_prompt("New emplopyee name?")
            .interact_text()
            .unwrap();


        let mut departments: Vec<&String> = company.teams.keys().collect();
        let return_option= String::from("Return");
        departments.push(&return_option);    

        let selection = Select::new()
            .with_prompt(format!("Assign {} to a department:", name))
            .items(&departments)
            .interact()
            .unwrap();

        match selection {
            0 => { /* TODO: Do this */ }
            1 => { /* TODO: Do that */ }
            2 => break,
            _ => unreachable!(),
        }
    }
    Ok(())
}



fn main() -> Result<(), Box<dyn Error>> {

    let options = ["Add employee", "List employees by department", "Exit"];

    let company = Company::new();
    loop {
        let choice = Select::new()
            .with_prompt("Choose an option")
            .items(options)
            .interact()?;

        match choice {
            0 => { add_employee_menu(&company);} 
            1 => { println!("That is done!");}
            2 => break,
            _ => unreachable!(),
        }
    }

    Ok(())
}
