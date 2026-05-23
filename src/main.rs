use std::collections::HashMap;
use std::fmt;

#[allow(unused)]
enum Token {
    Let,
    Drop,
    New,
    Ident(String),
    Equal,
}

#[allow(unused)]
#[derive(Clone)]
enum Expr {
    New,
    Var(String),
}

#[allow(unused)]
#[derive(Clone)]
enum Stmt {
    Let(String, Expr),
    Drop(String),
}

type Program = Vec<Stmt>;

#[allow(unused)]
#[derive(Debug)]
enum ResourceState {
    Available,
    Consumed,
}

#[allow(unused)]
type Context = HashMap<String, ResourceState>;

#[derive(Debug, PartialEq)]
enum Error {
    UndefinedVariable(String),
    AlreadyConsumed(String),
    DoubleDefinition(String),
    UnusedVariable(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

fn check_linearity(program: &[Stmt], ctx: &mut Context) -> Result<(), Error> {
    for stmt in program {
        // println!("{:?}", ctx);
        let stmt = stmt.clone();
        let _: Result<(), Error> = match stmt {
            Stmt::Let(var, e) => match e {
                Expr::New => {
                    let state = match ctx.get(&var) {
                        None => &ResourceState::Consumed, // Default to Consumed because both cases
                        // are ok
                        Some(s) => s,
                    };

                    match state {
                        ResourceState::Available => {
                            return Err::<(), Error>(Error::DoubleDefinition(var));
                        }
                        ResourceState::Consumed => {
                            ctx.insert(var, ResourceState::Available);
                            continue;
                        }
                    }
                }
                Expr::Var(rhs) => {
                    let lhs_state = match ctx.get(&var) {
                        None => &ResourceState::Consumed,
                        Some(s) => s,
                    };

                    let rhs_state = match ctx.get(&rhs) {
                        None => Err(Error::UndefinedVariable(rhs.clone())),
                        Some(s) => Ok(s),
                    }?;

                    match (lhs_state, rhs_state) {
                        (ResourceState::Available, _) => Err(Error::DoubleDefinition(var)),
                        (_, ResourceState::Consumed) => Err(Error::AlreadyConsumed(rhs)),
                        (_, ResourceState::Available) => {
                            ctx.insert(rhs, ResourceState::Consumed);
                            ctx.insert(var, ResourceState::Available);
                            continue;
                        }
                    }
                }
            },
            Stmt::Drop(var) => match ctx.get(&var) {
                None => Err(Error::UndefinedVariable(var)),
                Some(s) => {
                    // println!("Drop at state: {s:?}");
                    match s {
                        ResourceState::Consumed => {
                            return Err(Error::AlreadyConsumed(var));
                        }
                        ResourceState::Available => {
                            ctx.insert(var, ResourceState::Consumed);
                            continue;
                        }
                    }
                }
            },
        };
    }

    // println!("{:?}", ctx);

    for (var, state) in ctx.iter() {
        match state {
            ResourceState::Available => return Err(Error::UnusedVariable(var.clone())),
            ResourceState::Consumed => continue,
        }
    }
    Ok(())
}

fn test_linearity_check() {
    let programs: Vec<(Program, Error)> = vec![
        (
            vec![
                Stmt::Let("x".into(), Expr::New),
                Stmt::Let("x".into(), Expr::New),
                Stmt::Drop("x".into()),
            ],
            Error::DoubleDefinition("x".into()),
        ),
        (
            vec![
                Stmt::Let("y".into(), Expr::Var("x".into())),
                Stmt::Drop("y".into()),
            ],
            Error::UndefinedVariable("x".into()),
        ),
        (
            vec![
                Stmt::Let("x".into(), Expr::New),
                Stmt::Drop("x".into()),
                Stmt::Drop("x".into()),
            ],
            Error::AlreadyConsumed("x".into()),
        ),
        (
            vec![Stmt::Let("x".into(), Expr::New)],
            Error::UnusedVariable("x".into()),
        ),
    ];

    for (p, err) in programs {
        let mut ctx = HashMap::<String, ResourceState>::new();
        let result = check_linearity(&p, &mut ctx);
        assert_eq!(result.unwrap_err(), err);
    }

    println!("All linearity check tests passed!");
}

fn main() {
    test_linearity_check();
}
