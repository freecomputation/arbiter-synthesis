//! Replay the point at which a scheduler and an outstanding obligation part ways.
use arbiter_synthesis::{
    bundles::Profile,
    ownership::{Error, Runtime},
};

fn show(rt: &Runtime, event: &str) {
    let arbiter = rt
        .phase()
        .map_or_else(|| "off".to_string(), |s| s.to_string());
    println!(
        "{event:<26}  {:02b}      {:02b}    {:02b}    {:02b}     {arbiter}",
        rt.admitted(),
        rt.pending(),
        rt.held(),
        rt.failed()
    );
}

fn main() {
    let mut rt = Runtime::new(Profile::from_id(13).unwrap());
    println!("event                       admit   queue held  failed phase");
    rt.configure(3).unwrap();
    rt.submit(3).unwrap();
    show(&rt, "A and B request X");
    let b = rt.dispatch()[1].unwrap();
    show(&rt, "B starts operation 1");
    rt.configure(1).unwrap();
    show(&rt, "revoke B, retire table");
    assert_eq!(rt.dispatch(), [None; 4]);
    show(&rt, "A still blocked");
    rt.fail(1).unwrap();
    show(&rt, "B fails");
    assert_eq!(rt.confirm_fence(1, 0), Err(Error::StaleFence));
    show(&rt, "reject stale fence");
    rt.confirm_fence(1, b.serial).unwrap();
    show(&rt, "device confirms stop");
    let a = rt.dispatch()[0].unwrap();
    show(&rt, "A starts operation 1");
    assert_eq!(rt.complete(b), Err(Error::StaleCompletion));
    show(&rt, "reject late B completion");
    rt.complete(a).unwrap();
    show(&rt, "A finishes");
}
