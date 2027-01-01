// Two clients, one device, two issue numbers per client. A client's
// admission/queue status and the device's owner are independent. In
// particular, an excluded or failed client can still own the device.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
enum Status {
    #[default]
    Excluded,
    Ready,
    Queued,
    Failed,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
struct Client {
    status: Status,
    issued: u8,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub struct State {
    clients: [Client; 2],
    owner: Option<usize>,
    a_first: bool,
}

impl State {
    pub fn view(self) -> [u8; 7] {
        use Status::*;
        let [a, b] = self.clients;
        let mask = |x: bool, y: bool| u8::from(x) + 2 * u8::from(y);
        [
            mask(
                matches!(a.status, Ready | Queued),
                matches!(b.status, Ready | Queued),
            ),
            mask(a.status == Queued, b.status == Queued),
            mask(self.owner == Some(0), self.owner == Some(1)),
            mask(a.status == Failed, b.status == Failed),
            u8::from(self.a_first),
            a.issued,
            b.issued,
        ]
    }

    // Tentative updates keep rejected multi-client events atomic.
    pub fn step(&mut self, event: u8) -> Option<u8> {
        let mut next = *self;
        let grant = next.apply(event)?;
        *self = next;
        Some(grant)
    }

    fn apply(&mut self, event: u8) -> Option<u8> {
        use Status::*;
        match event {
            0..=3 => {
                for (i, c) in self.clients.iter_mut().enumerate() {
                    let admit = event & (1 << i) != 0;
                    match (admit, c.status) {
                        (true, Failed) => return None,
                        (true, Excluded) => c.status = Ready,
                        (false, Ready | Queued) => c.status = Excluded,
                        _ => continue,
                    }
                    self.a_first = false;
                }
            }
            5..=7 => {
                for (i, c) in self.clients.iter_mut().enumerate() {
                    if (event - 4) & (1 << i) == 0 {
                        continue;
                    }
                    if c.status != Ready || self.owner == Some(i) || c.issued == 2 {
                        return None;
                    }
                    c.status = Queued;
                }
            }
            8 => {
                if self.owner.is_some() {
                    return Some(0);
                }
                let winner = match self.clients.map(|c| c.status) {
                    [Queued, Queued] => {
                        let first = if self.a_first { 0 } else { 1 };
                        self.a_first = !self.a_first;
                        first
                    }
                    [Queued, _] => 0,
                    [_, Queued] => 1,
                    _ => return Some(0),
                };
                self.clients[winner].status = Ready;
                self.clients[winner].issued += 1;
                self.owner = Some(winner);
                return Some(1 << winner);
            }
            9..=16 => {
                let i = usize::from((event - 9) / 4);
                if self.owner != Some(i) || self.clients[i].issued != (event - 9) % 4 {
                    return None;
                }
                self.owner = None;
            }
            17..=18 => {
                let i = usize::from(event - 17);
                match self.clients[i].status {
                    Ready | Queued => self.a_first = false,
                    Excluded if self.owner == Some(i) => (),
                    _ => return None,
                }
                self.clients[i].status = Failed;
            }
            19..=26 => {
                let i = usize::from((event - 19) / 4);
                if self.clients[i].status != Failed || self.clients[i].issued != (event - 19) % 4 {
                    return None;
                }
                self.clients[i].status = Excluded;
                if self.owner == Some(i) {
                    self.owner = None;
                }
            }
            _ => return None,
        }
        Some(0)
    }
}
