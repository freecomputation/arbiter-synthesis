//! Compile a checked synchronous plan to six single-bit lookup tables.
//! The native trial runs concurrent proposals against the same logic.
use arbiter_synthesis::bundles::{check, synthesize, Edge, Plan, Profile, MASKS, PROFILES};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Barrier,
};
use std::thread;

struct Logic {
    // Address bits 5..4 select the current phase and bits 3..0 the request.
    // Output bits 3..0 encode grants, bits 5..4 encode the next phase.
    planes: [u64; 6],
}

impl Logic {
    fn compile(plan: &Plan) -> Self {
        let mut planes = [0; 6];
        for phase in 0..plan.states() {
            for r in 0..MASKS {
                let word = match plan.edge(phase, r) {
                    Some(edge) => (edge.next << 4) | edge.grant,
                    None => phase << 4, // invalid request, hold phase
                };
                let address = (phase << 4) | r;
                for (i, plane) in planes.iter_mut().enumerate() {
                    *plane |= u64::from((word >> i) & 1) << address;
                }
            }
        }
        // A spare phase encoding gives no grant and returns to zero on enable.
        Self { planes }
    }

    fn edge(&self, phase: u8, request: u8, reset: bool, enable: bool) -> Edge {
        if reset {
            return Edge::default();
        }
        if !enable {
            return Edge {
                grant: 0,
                next: phase,
            };
        }
        let address = phase * MASKS + request;
        let mut word = 0;
        for (i, plane) in self.planes.iter().enumerate() {
            word |= (((plane >> address) & 1) as u8) << i;
        }
        Edge {
            grant: word & 15,
            next: word >> 4,
        }
    }

    fn verilog(&self, registered: bool) {
        println!(
            "module arbiter(input wire clk, reset, enable, input wire [3:0] request,
               output wire [3:0] grant, output wire [1:0] phase);
  wire [5:0] addr = {{phase, request}};"
        );
        for (i, plane) in self.planes.iter().enumerate() {
            println!("  localparam [63:0] LUT{i} = 64'h{plane:016x};");
        }
        println!(
            "  assign grant = (enable && !reset) ?
      {{LUT3[addr], LUT2[addr], LUT1[addr], LUT0[addr]}} : 4'b0;"
        );
        if registered {
            println!(
                "  reg [1:0] q;
  assign phase = q;
  always @(posedge clk) begin
    if (reset) q <= 2'b0;
    else if (enable) q <= {{LUT5[addr], LUT4[addr]}};
  end"
            );
        } else {
            println!("  assign phase = 2'b0;");
        }
        println!("endmodule");
    }
}

fn expected(plan: &Plan, phase: u8, r: u8, reset: bool, enable: bool) -> Edge {
    if reset || (enable && phase >= plan.states()) {
        Edge::default()
    } else if enable && plan.profile().admits(r) {
        plan.edge(phase, r).unwrap()
    } else {
        Edge {
            grant: 0,
            next: phase,
        }
    }
}

fn vectors(plan: &Plan, phases: u8, mut visit: impl FnMut(u8, u8, bool, bool, Edge)) {
    for s in 0..phases {
        for r in 0..MASKS {
            for reset in [false, true] {
                for enable in [false, true] {
                    visit(s, r, reset, enable, expected(plan, s, r, reset, enable));
                }
            }
        }
    }
}

// Every mediated plan advances by one phase on a full request. Use that
// fact to set up each trial through the ports, without internal force.
fn testbench(plan: &Plan) {
    let active = plan.profile().active();
    println!(
        "module tb;
  reg clk, reset, enable;
  reg [3:0] request;
  wire [3:0] grant;
  wire [1:0] phase;
  arbiter dut(clk, reset, enable, request, grant, phase);
  task tick;
    begin
      #1 clk = 1; #1 clk = 0; #1;
    end
  endtask
  task probe;
    input [1:0] start;
    input [3:0] req;
    input rst, en;
    input [3:0] g;
    input [1:0] successor;
    begin
      reset = 1; enable = 0; request = {active}; tick;
      reset = 0; enable = 1;
      repeat (start) tick;
      if (phase !== start) $fatal(1, \"setup failed\");
      reset = rst; enable = en; request = req; #1;
      if (grant !== g) $fatal(1, \"grant at phase %d request %h\", start, req);
      tick;
      if (phase !== successor) $fatal(1, \"next phase at %d request %h\", start, req);
    end
  endtask
  initial begin
    clk = 0;"
    );
    vectors(plan, plan.states(), |s, r, rst, en, e| {
        println!(
            "    probe({s}, {r}, {}, {}, {}, {});",
            u8::from(rst),
            u8::from(en),
            e.grant,
            e.next
        );
    });
    println!(
        "    $display(\"PASS {} vectors\");
    $finish;
  end
endmodule",
        u16::from(plan.states()) * 64
    );
}

const WORKERS: usize = 4;
const ROUNDS: usize = 4096;

// All workers propose transitions for four continuously requesting X users.
// The atomic word stores a monotonically increasing commit number and two
// phase bits. The commit number prevents stale proposals after a full cycle.
fn native_trial() {
    let plan = synthesize(Profile::from_id(1885).unwrap());
    let gates = Logic::compile(&plan);
    let state = AtomicUsize::new(0);
    let start = Barrier::new(WORKERS);
    let propose = || {
        let mut log = Vec::with_capacity(ROUNDS);
        let mut stale = 0;
        let mut prior = state.load(Ordering::Acquire);
        start.wait(); // All workers have read the initial word before any CAS.
        while log.len() < ROUNDS {
            let edge = gates.edge((prior & 3) as u8, 15, false, true);
            let index = prior >> 2;
            let update = ((index + 1) << 2) | usize::from(edge.next);
            match state.compare_exchange(prior, update, Ordering::AcqRel, Ordering::Acquire) {
                Ok(_) => {
                    log.push((index, edge));
                    prior = update;
                }
                Err(observed) => {
                    stale += 1;
                    prior = observed;
                }
            }
        }
        (log, stale)
    };
    let mut trace = Vec::with_capacity(WORKERS * ROUNDS);
    let mut rejected = 0;
    thread::scope(|scope| {
        let workers = [(); WORKERS].map(|_| scope.spawn(propose));
        for worker in workers {
            let (log, stale) = worker.join().unwrap();
            trace.extend(log);
            rejected += stale;
        }
    });
    assert!(rejected >= WORKERS - 1);
    trace.sort_unstable_by_key(|&(i, _)| i);
    let mut phase = 0;
    let mut grants = [0usize; 4];
    for (seq, &(index, edge)) in trace.iter().enumerate() {
        assert_eq!(index, seq);
        assert_eq!(plan.edge(phase, 15), Some(edge));
        assert_eq!(edge.grant.count_ones(), 1);
        grants[edge.grant.trailing_zeros() as usize] += 1;
        phase = edge.next;
    }
    assert_eq!(grants, [ROUNDS; 4]);
    assert_eq!(
        state.load(Ordering::Acquire),
        (trace.len() << 2) | usize::from(phase)
    );
    println!(
        "native workers {WORKERS} commits {} grants {grants:?}",
        trace.len()
    );
    println!("stale proposals rejected, serial replay matched");
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() {
        let mut total = 0;
        let mut registered = 0;
        for id in 0..PROFILES {
            let plan = synthesize(Profile::from_id(id).unwrap());
            check(&plan).unwrap();
            let logic = Logic::compile(&plan);
            registered += u32::from(plan.mediated());
            vectors(&plan, 4, |s, r, rst, en, edge| {
                assert_eq!(
                    logic.edge(s, r, rst, en),
                    edge,
                    "profile {id}, phase {s}, mask {r}"
                );
                total += 1;
            });
        }
        println!("profiles {PROFILES} registered {registered}");
        println!("lookup vectors verified {total}");
        return native_trial();
    }
    if let [flag, id] = &args[..] {
        if let Some(profile) = id.parse().ok().and_then(Profile::from_id) {
            let plan = synthesize(profile);
            check(&plan).unwrap();
            match flag.as_str() {
                "--verilog" => return Logic::compile(&plan).verilog(plan.mediated()),
                "--testbench" => return testbench(&plan),
                _ => (),
            }
        }
    }
    eprintln!(
        "usage: hardware [--verilog ID | --testbench ID] (ID 0 to {})",
        PROFILES - 1
    );
    std::process::exit(2);
}
