use santiago::lexer::LexerRules;
use santiago::grammar::Grammar;
use svg_fmt::*;

fn lexer_rules() -> LexerRules {
    santiago::lexer_rules!(
        "DEFAULT" | "INT" = pattern r"[0-9]+";
        "DEFAULT" | "PENUP" = string r"penup";
        "DEFAULT" | "PENDOWN" = string r"pendown";
        "DEFAULT" | "FORWARD" = string r"forward";
        "DEFAULT" | "BACKWARD" = string r"backward";
        "DEFAULT" | "RIGHT" = string r"right";
        "DEFAULT" | "LEFT" = string r"left";
        "DEFAULT" | "WS" = pattern r"\s+" => |lexer| lexer.skip();
    )
}

#[derive(Debug)]
enum AST{
    Program(Vec<AST>),
    Command(Vec<AST>),
    PenUp,
    PenDown,
    Forward,
    Backward,
    Right,
    Left,
    Number(i32),
    None,
}

fn grammar() -> Grammar<AST> {
    santiago::grammar!(
        "program" => rules "command" "program" => AST::Program;
        "program" => empty => |_| AST::None;

        "command" => rules "order" "number" => AST::Command;
        "command" => rules "pen" => AST::Command;

        "pen" => lexemes "PENUP" => |_| AST::PenUp;
        "pen" => lexemes "PENDOWN" => |_| AST::PenDown;

        "order" => lexemes "FORWARD"  => |_| AST::Forward;
        "order" => lexemes "BACKWARD"  => |_| AST::Backward;
        "order" => lexemes "RIGHT"  => |_| AST::Right;
        "order" => lexemes "LEFT"  => |_| AST::Left;

        "number" => lexemes "INT" => |lexemes| AST::Number(str::parse(&lexemes[0].raw).unwrap());
    )
}

fn eval(ast: &AST)->(){
    match ast {
        AST::Program(program) => {
            for item in program {
                eval(item);
            }
        },
        AST::Command(command) => {
            match command[0] {
                AST::PenUp => {
                    print!("Crayon baissé\n");
                },
                AST::PenDown => {
                    print!("Crayon levé\n");
                },
                AST::Forward => {
                    print!("Avance de ");
                    eval(&command[1]);
                    print!(" unités.\n");
                }
                AST::Backward => {
                    print!("Recule de ");
                    eval(&command[1]);
                    print!(" unités.\n");}
                AST::Right => {
                    print!("Tourne de ");
                    eval(&command[1]);
                    print!(" degrés à droite.\n");
                }
                AST::Left => {
                    print!("Tourne de ");
                    eval(&command[1]);
                    print!(" degrés à gauche.\n");
                }
                _ => {println!("Error: incorrect command. Usage : <order> <u32> or <pen_position>");}
            }
        },
        AST::None => {
            println!("Stop")
        },
        AST::Number(n) => {
            print!("{}", n);
        },
        _ => {println!("Erreur inconnue")}
    }
}

pub struct Turtle{
    x_pos:f32,
    y_pos:f32,
    orientation:f32,
    pen_down:bool,
}
impl Turtle{
    pub fn new() -> Turtle{Turtle{x_pos:0.0, y_pos: 0.0, orientation:0.0, pen_down:false}}

    pub fn walk(&mut self, n:i32){
        let rad = self.orientation / 180.0 * std::f32::consts::PI;
        self.x_pos += (n as f32)*rad.cos();
        self.y_pos += (n as f32)*rad.sin();
    }

    pub fn turn(&mut self, n:i32){
        self.orientation = (self.orientation + n as f32) % 360.0
    }
}

pub struct Logo{
    turtle: Turtle,
    svg:String
}

impl Logo{
    pub fn new() -> Logo{
        Logo{turtle: Turtle::new(), svg:String::new()}
    }

    pub fn draw(self,x1:f32,y1:f32) -> String{
        format!("\n{}{}", Indentation{n:1}, Path {
                ops: vec![
                    PathOp::MoveTo { x: x1, y: y1},
                    PathOp::LineTo { x: self.turtle.x_pos, y: self.turtle.y_pos},
                ],
                style: Style {
                    fill: Fill::None,
                    opacity: 0.0,
                    stroke: Stroke::Color(red(), 3.0),
                    stroke_opacity: 1.0
                },
                comment: None
            }
        )
    }

    pub fn compile(&mut self, ast: &AST)->(String) {
        if self.svg == "".to_string() {
            self.svg = format!("{}{}\n",self.svg,BeginSvg{w:300.0,h:200.0});
        }
        match ast {
            AST::Program(program) => {
                for item in program {
                    self.svg = format!("{}\n{}", self.svg, self.compile(item))
                };
            }
            AST::Command(command) => {},

            AST::PenUp => {
                self.turtle.pen_down = false;
                "".to_string()
            },
            AST::PenDown => {
                self.turtle.pen_down = true;
                "".to_string()
            },
            AST::Forward => {
                let x1 = self.turtle.x_pos;
                let y1 = self.turtle.y_pos;
                let n = ;
                self.turtle.walk(n);
                if self.turtle.pen_down {
                    self.draw(x1:f32,y1:f32)
                }else{
                    "".to_string()
                }
            },
            AST::Backward => {
                let x1 = self.turtle.x_pos;
                let y1 = self.turtle.y_pos;
                let n = ;
                self.turtle.walk(-n);
                if self.turtle.pen_down {
                    self.draw(x1:f32,y1:f32)
                }else{
                    "".to_string()
                }
            },
            AST::Right => {
                let n = ;
                self.turtle.turn(-n);
                "".to_string()
            },
            AST::Left => {
                let n = ;
                self.turtle.turn(n);
                "".to_string()
            },

            AST::Number(_) => {},
            AST::None => {
                format!("{}\n",EndSvg)
            },
        }
    }
}


fn main() {
    let input = "forward 100";

    let lexer_rules = lexer_rules();
    let grammar = grammar();

    let lexemes = santiago::lexer::lex(&lexer_rules, &input).unwrap();
    let parse_trees = &santiago::parser::parse(&grammar, &lexemes).expect("syntax error")[0];

    //println!("{:#?}", parse_trees);
    //println!("{:?}", parse_trees.as_abstract_syntax_tree());
    //eval(&parse_trees.as_abstract_syntax_tree());


}
