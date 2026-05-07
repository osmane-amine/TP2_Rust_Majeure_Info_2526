use svg_fmt::*;

fn main() {
    println!("{}", BeginSvg{w:300.0,h:200.0});
    let paths = vec![
        ((100.0, 100.0), (200.0, 100.0)),
        ((200.0, 100.0), (200.0, 200.0)),
        ((200.0, 200.0), (100.0, 200.0)),
        ((100.0, 200.0), (100.0, 100.0))];
    for path in paths {
        println!("{}{}", Indentation{n:1}, Path {
            ops: vec![PathOp::MoveTo { x: path.0.0, y: path.0.1 },
                      PathOp::LineTo { x: path.1.0, y: path.1.1 }],
            style: Style {
                fill: Fill::None,
                opacity: 0.0,
                stroke: Stroke::Color(red(), 3.0),
                stroke_opacity: 1.0
            },
            comment: None });
    }
    println!("{}", EndSvg);
}
