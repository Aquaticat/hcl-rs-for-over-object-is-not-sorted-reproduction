use hcl::eval::{Context, Evaluate};

fn main() {
    let body = hcl::parse("x = [for k, v in {b = 1, a = 2} : k]").unwrap();
    let expr = body.attributes().next().unwrap().expr().clone();
    println!("{:?}", expr.evaluate(&Context::new()));
}
