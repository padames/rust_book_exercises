use dialoguer::{Input,Select};
use std::error::Error;
use exercises::Company;

fn add_employee_menu(company: &mut Company) -> Result<(), Box<dyn Error>> {
    'outer: loop {
        let name: String = Input::new()
            .with_prompt("New emplopyee name?")
            .interact_text()
            .unwrap();

        'inner: loop {

            let mut menu_choices = company.departments.clone();
            menu_choices.push("Done");

            println!("Assign {} to one or more departments:", name );
            let selection = Select::new()
                .with_prompt(format!("Choose 'Done' to add a different employee" ))
                .items(&menu_choices)
                .interact()?;

            if selection == menu_choices.len() - 1 {
                break 'inner;
            }
            
            let department_selection = company.departments[selection];
            company.add_employee_to_department(&name,&department_selection);
        
        }
        let more_entries: String = Input::new()
            .with_prompt("Another employee? [Y|y|Yes|yes|N|n|No|no")
            .validate_with(|input: &String| -> Result<(), &str> {
                if input.starts_with(&['Y','y', 'N','n']){
                    Ok(())
                } else {
                    Err("This is not a mail address")
                }
            })
            .interact()
            .unwrap();

        if more_entries.starts_with(&['Y','y']) {
            continue 'outer;
        }
        else {
            break 'outer;
        }

    }

    Ok(())
}



fn main() -> Result<(), Box<dyn Error>> {

    let options = ["Add employee", "List employees by department", "Exit"];

    let mut company = Company::new();

    loop {
        let choice = Select::new()
            .with_prompt("Choose an option")
            .items(options)
            .interact()?;

        match choice {
            0 => { _ = add_employee_menu(&mut company)?;} 
            1 => { println!("That is done!");}
            2 => break,
            _ => unreachable!(),
        }
    }

    Ok(())
}
