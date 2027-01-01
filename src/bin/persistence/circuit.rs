//! Compile the failure-aware machine into a synchronous ROM.
//! Compare the quotient against every transition of the original graph.
use super::{count, explore, minimize, Graph, Output};

const EVENTS: usize = 27;
const WIDTH: usize = 9;

fn encode(out: Output) -> u16 {
    match out {
        Output::Accept => 0,
        Output::Reject(n @ 1..=6) => n.into(),
        Output::Issue(client @ 1..=2, serial @ 1..=2) => {
            8 + 2 * u16::from(client - 1) + u16::from(serial - 1)
        }
        _ => unreachable!(),
    }
}

fn compile(g: &Graph, classes: &[usize]) -> Vec<u16> {
    assert_eq!(classes[0], 0);
    assert_eq!(count(classes), 263);
    let mut rom = vec![u16::MAX; count(classes) * EVENTS];
    for (id, row) in g.rows.iter().enumerate() {
        assert_eq!(row.len(), EVENTS);
        for (event, &(out, next)) in row.iter().enumerate() {
            let word = (encode(out) << WIDTH) | classes[next] as u16;
            let slot = &mut rom[classes[id] * EVENTS + event];
            assert!(*slot == u16::MAX || *slot == word);
            *slot = word;
        }
    }
    assert!(rom.iter().all(|&w| w < 1 << 13));
    rom
}

// Reset and drive only external ports. Paths are shortest traces to
// every original state, including states merged by minimization.
fn bench(g: &Graph, classes: &[usize]) {
    let mut paths = vec![Vec::new(); g.rows.len()];
    for (id, row) in g.rows.iter().enumerate() {
        for (e, &(_, to)) in row.iter().enumerate() {
            if to != 0 && paths[to].is_empty() {
                let mut path = paths[id].clone();
                path.push(e);
                paths[to] = path;
            }
        }
    }
    let header = r#"module tb;
  reg clk, reset;
  reg [4:0] cmd;
  wire [3:0] reply;
  wire [8:0] state;
  service dut(clk,reset,cmd,reply,state);
  task tick;
    begin
      #1 clk = 1; #1 clk = 0; #1;
    end
  endtask
  task check;
    input [4:0] e;
    input [3:0] r;
    input [8:0] s;
    begin
      cmd = e; tick;
      if (reply !== r || state !== s)
        $fatal(1, "command %d gave %d/%d expected %d/%d", e, reply, state, r, s);
    end
  endtask
  task reach;
    input integer id;
    begin
      reset = 1; check(8, 0, 0); reset = 0;
      case (id)"#;
    println!("{header}");
    for (id, path) in paths.iter().enumerate() {
        println!("        {id}: begin");
        let mut s = 0;
        for &e in path {
            let (out, next) = g.rows[s][e];
            println!("          check({e}, {}, {});", encode(out), classes[next]);
            s = next;
        }
        assert_eq!(s, id);
        println!("        end");
    }
    println!("      endcase\n    end\n  endtask\n  initial begin\n    clk = 0;");
    for (id, row) in g.rows.iter().enumerate() {
        for (e, &(out, next)) in row.iter().enumerate() {
            println!(
                "    reach({id}); check({e}, {}, {});",
                encode(out),
                classes[next]
            );
        }
        println!("    reach({id});");
        for e in EVENTS..32 {
            println!("    check({e}, 15, {});", classes[id]);
        }
    }
    println!(
        "    $display(\"PASS {} transitions, {} reserved inputs\");",
        g.rows.len() * EVENTS,
        g.rows.len() * (32 - EVENTS)
    );
    println!("    $finish;\n  end\nendmodule");
}

pub fn emit(mode: &str) {
    let g = explore(EVENTS as u8);
    let classes = minimize(&g, |x| x);
    let words = compile(&g, &classes);
    match mode {
        "--rom" => {
            for word in words {
                println!("{word:04x}");
            }
        }
        "--verilog" => {
            assert_eq!(words.len(), 7101);
            println!("{}", SERVICE);
        }
        "--testbench" => bench(&g, &classes),
        _ => {
            eprintln!("usage: persistence [--rom | --verilog | --testbench]");
            std::process::exit(2);
        }
    }
}

#[test]
fn every_concrete_transition_has_the_correct_rom_word() {
    let g = explore(EVENTS as u8);
    let c = minimize(&g, |x| x);
    let words = compile(&g, &c);
    for (i, row) in g.rows.iter().enumerate() {
        for (e, &(out, next)) in row.iter().enumerate() {
            let word = words[c[i] * EVENTS + e];
            let reply = match (word >> WIDTH) as u8 {
                0 => Output::Accept,
                n @ 1..=6 => Output::Reject(n),
                n @ 8..=11 => Output::Issue(1 + (n - 8) / 2, 1 + n % 2),
                _ => panic!("undefined reply"),
            };
            assert_eq!((reply, usize::from(word & 511)), (out, c[next]));
        }
    }
}

const SERVICE: &str = r#"module service(input wire clk, reset, input wire [4:0] cmd,
               output wire [3:0] reply, output wire [8:0] state);
  reg [12:0] rom [0:7100];
  initial $readmemh("service.hex", rom);
  reg [12:0] word;
  reg invalid;
  wire [12:0] addr = state * 13'd27 + cmd;
  always @(posedge clk) begin
    invalid <= !reset && (cmd >= 27);
    if (reset) word <= 0;
    else if (cmd < 27) word <= rom[addr];
  end
  assign state = word[8:0];
  assign reply = invalid ? 4'd15 : word[12:9];
endmodule"#;
