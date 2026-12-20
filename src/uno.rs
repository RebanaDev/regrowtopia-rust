//! Aturan permainan kartu UNO dari `lua/proton_uno.lua`, ditulis ulang sebagai
//! pustaka Rust murni bebas dari mesin Proton.
//!
//! Model aturan sengaja dipisahkan dari mesin supaya bisa diuji tanpa klien.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Color {
    Red,
    Green,
    Blue,
    Yellow,
}

pub const COLORS: [Color; 4] = [Color::Red, Color::Green, Color::Blue, Color::Yellow];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Number(u8),
    Skip,
    Reverse,
    DrawTwo,
    Wild,
    DrawFour,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card {
    pub id: u8,
    pub color: Option<Color>,
    pub kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Phase {
    Turn,
    Drawn,
    ChooseStart,
    Challenge,
    RoundOver,
    MatchOver,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Player {
    Human,
    Bot,
}

impl Player {
    #[must_use]
    pub fn other(self) -> Self {
        match self {
            Self::Human => Self::Bot,
            Self::Bot => Self::Human,
        }
    }
}

#[derive(Clone, Copy)]
struct Challenge {
    offender: Player,
    illegal: bool,
}

pub struct Uno<R> {
    hands: [Vec<Card>; 2],
    deck: Vec<Card>,
    discard: Vec<Card>,
    scores: [u32; 2],
    dealer: Player,
    round: u32,
    revision: u32,
    turn: Player,
    phase: Phase,
    color: Option<Color>,
    winner: Option<Player>,
    risk: Option<Player>,
    pending: Option<Challenge>,
    drawn: Option<u8>,
    blocked: u8,
    random: R,
}

impl<R: FnMut(usize) -> usize> Uno<R> {
    /// `random` mengembalikan indeks mulai dari 0 dan harus lebih kecil dari batas.
    pub fn new(random: R) -> Self {
        let mut game = Self {
            hands: Default::default(),
            deck: Vec::new(),
            discard: Vec::new(),
            scores: [0; 2],
            dealer: Player::Human,
            round: 0,
            revision: 0,
            turn: Player::Human,
            phase: Phase::Turn,
            color: None,
            winner: None,
            risk: None,
            pending: None,
            drawn: None,
            blocked: 0,
            random,
        };
        game.new_round();
        game
    }

    #[must_use]
    pub fn hand(&self, p: Player) -> &[Card] {
        &self.hands[p as usize]
    }

    #[must_use]
    pub fn top(&self) -> Card {
        *self.discard.last().unwrap()
    }

    #[must_use]
    pub fn turn(&self) -> Player {
        self.turn
    }

    #[must_use]
    pub fn phase(&self) -> Phase {
        self.phase
    }

    #[must_use]
    pub fn color(&self) -> Option<Color> {
        self.color
    }

    #[must_use]
    pub fn score(&self, p: Player) -> u32 {
        self.scores[p as usize]
    }

    #[must_use]
    pub fn winner(&self) -> Option<Player> {
        self.winner
    }

    #[must_use]
    pub fn round(&self) -> u32 {
        self.round
    }

    #[must_use]
    pub fn revision(&self) -> u32 {
        self.revision
    }

    #[must_use]
    pub fn uno_risk(&self) -> Option<Player> {
        self.risk
    }

    fn shuffle(&mut self) {
        for i in (1..self.deck.len()).rev() {
            self.deck.swap(i, (self.random)(i + 1));
        }
    }

    fn one(&mut self) -> Option<Card> {
        if self.deck.is_empty() && self.discard.len() > 1 {
            let top = self.discard.pop().unwrap();
            self.deck = std::mem::replace(&mut self.discard, vec![top]);
            self.shuffle();
        }
        self.deck.pop()
    }

    fn take(&mut self, p: Player, n: usize) {
        for _ in 0..n {
            let Some(card) = self.one() else { break };
            self.hands[p as usize].push(card);
        }
        if self.risk == Some(p) && self.hand(p).len() != 1 {
            self.risk = None;
        }
    }

    fn has_color(&self, p: Player, except: usize) -> bool {
        self.hand(p)
            .iter()
            .enumerate()
            .any(|(i, card)| i != except && card.color.is_some() && card.color == self.color)
    }

    fn color_counts(&self, p: Player) -> [i32; 4] {
        let mut counts = [0; 4];
        for card in self.hand(p) {
            if let Some(color) = card.color {
                counts[color as usize] += 1;
            }
        }
        counts
    }

    fn best_color(&self, p: Player) -> Color {
        let counts = self.color_counts(p);
        COLORS
            .into_iter()
            .rev()
            .max_by_key(|&color| counts[color as usize])
            .unwrap()
    }

    fn matches(&self, card: Card) -> bool {
        card.color.is_none() || card.color == self.color || card.kind == self.top().kind
    }

    #[must_use]
    pub fn can_play(&self, p: Player, index: usize) -> bool {
        self.turn == p
            && matches!(self.phase, Phase::Turn | Phase::Drawn)
            && self.hand(p).get(index).is_some_and(|&card| {
                (self.phase != Phase::Drawn || self.drawn == Some(card.id)) && self.matches(card)
            })
    }

    fn finish(&mut self) {
        let Some(winner) = [Player::Human, Player::Bot]
            .into_iter()
            .find(|&p| self.hand(p).is_empty())
        else {
            return;
        };
        let points: u32 = self
            .hand(winner.other())
            .iter()
            .map(|card| match card.kind {
                Kind::Number(n) => u32::from(n),
                Kind::Wild | Kind::DrawFour => 50,
                _ => 20,
            })
            .sum();
        self.scores[winner as usize] += points;
        self.winner = Some(winner);
        self.phase = if self.score(winner) >= 500 {
            Phase::MatchOver
        } else {
            Phase::RoundOver
        };
        self.revision += 1;
    }

    pub fn new_round(&mut self) {
        self.dealer = self.dealer.other();
        self.round += 1;
        self.hands.iter_mut().for_each(Vec::clear);
        self.deck.clear();
        self.discard.clear();
        self.risk = None;
        self.pending = None;
        self.drawn = None;
        self.winner = None;
        self.blocked = 0;
        let mut add = |color, kind| {
            self.deck.push(Card {
                id: self.deck.len() as u8 + 1,
                color,
                kind,
            });
        };
        for color in COLORS.map(Some) {
            add(color, Kind::Number(0));
            for kind in (1..=9)
                .map(Kind::Number)
                .chain([Kind::Skip, Kind::Reverse, Kind::DrawTwo])
            {
                add(color, kind);
                add(color, kind);
            }
        }
        for _ in 0..4 {
            add(None, Kind::Wild);
            add(None, Kind::DrawFour);
        }
        self.shuffle();
        for _ in 0..7 {
            self.take(Player::Human, 1);
            self.take(Player::Bot, 1);
        }
        let mut top = self.one().unwrap();
        while top.kind == Kind::DrawFour {
            self.deck.push(top);
            self.shuffle();
            top = self.one().unwrap();
        }
        self.discard.push(top);
        self.color = top.color;
        self.turn = self.dealer.other();
        self.phase = Phase::Turn;
        match top.kind {
            Kind::Skip | Kind::Reverse => self.turn = self.turn.other(),
            Kind::DrawTwo => {
                self.take(self.turn, 2);
                self.turn = self.turn.other();
            }
            Kind::Wild => self.phase = Phase::ChooseStart,
            _ => {}
        }
        self.revision += 1;
    }

    pub fn choose_start(&mut self, p: Player, color: Color) -> bool {
        if self.phase != Phase::ChooseStart || self.turn != p {
            return false;
        }
        self.color = Some(color);
        self.phase = Phase::Turn;
        self.revision += 1;
        true
    }

    pub fn play(&mut self, p: Player, index: usize, color: Option<Color>, announced: bool) -> bool {
        if !self.can_play(p, index) {
            return false;
        }
        let card = self.hand(p)[index];
        let Some(color) = card.color.or(color) else {
            return false;
        };
        let illegal = card.kind == Kind::DrawFour && self.has_color(p, index);
        self.hands[p as usize].remove(index);
        self.discard.push(card);
        self.color = Some(color);
        self.drawn = None;
        self.blocked = 0;
        self.risk = (self.hand(p).len() == 1 && !announced).then_some(p);
        self.phase = Phase::Turn;
        self.turn = p.other();
        match card.kind {
            Kind::Skip | Kind::Reverse => self.turn = p,
            Kind::DrawTwo => {
                self.take(p.other(), 2);
                self.turn = p;
            }
            Kind::DrawFour => {
                self.pending = Some(Challenge {
                    offender: p,
                    illegal,
                });
                self.phase = Phase::Challenge;
            }
            _ => {}
        }
        self.revision += 1;
        if self.phase != Phase::Challenge {
            self.finish();
        }
        true
    }

    pub fn resolve(&mut self, p: Player, challenge: bool) -> bool {
        let Some(pending) = self.pending else {
            return false;
        };
        if self.phase != Phase::Challenge || pending.offender.other() != p {
            return false;
        }
        if challenge && pending.illegal {
            self.take(pending.offender, 4);
            self.turn = p;
        } else {
            self.take(p, if challenge { 6 } else { 4 });
            self.turn = pending.offender;
        }
        self.pending = None;
        self.phase = Phase::Turn;
        self.drawn = None;
        self.revision += 1;
        self.finish();
        true
    }

    pub fn draw(&mut self, p: Player) -> bool {
        if self.turn != p || self.phase != Phase::Turn {
            return false;
        }
        self.risk = None;
        if let Some(card) = self.one() {
            self.hands[p as usize].push(card);
            self.blocked = 0;
            if self.matches(card) {
                self.phase = Phase::Drawn;
                self.drawn = Some(card.id);
            } else {
                self.turn = p.other();
            }
        } else {
            self.blocked += 1;
            self.turn = p.other();
            if self.blocked >= 2 {
                self.phase = Phase::RoundOver;
            }
        }
        self.revision += 1;
        true
    }

    pub fn pass(&mut self, p: Player) -> bool {
        if self.phase != Phase::Drawn || self.turn != p {
            return false;
        }
        self.drawn = None;
        self.phase = Phase::Turn;
        self.turn = p.other();
        self.revision += 1;
        true
    }

    pub fn call_uno(&mut self, p: Player) -> bool {
        if self.risk != Some(p) || self.hand(p).len() != 1 {
            return false;
        }
        self.risk = None;
        self.revision += 1;
        true
    }

    pub fn catch(&mut self, p: Player) -> bool {
        if self.risk != Some(p.other()) {
            return false;
        }
        self.take(p.other(), 2);
        self.risk = None;
        self.revision += 1;
        true
    }

    pub fn ai(&mut self, p: Player) -> bool {
        if self.turn != p {
            return false;
        }
        if self.phase == Phase::ChooseStart {
            return self.choose_start(p, self.best_color(p));
        }
        if self.risk == Some(p.other()) && (self.random)(100) < 75 {
            return self.catch(p);
        }
        if self.phase == Phase::Challenge {
            let challenge = self.hand(p.other()).len() >= 4 && (self.random)(100) < 30;
            return self.resolve(p, challenge);
        }
        if !matches!(self.phase, Phase::Turn | Phase::Drawn) {
            return false;
        }
        let counts = self.color_counts(p);
        let special = if self.hand(p.other()).len() < 4 {
            25
        } else {
            12
        };
        let best = self
            .hand(p)
            .iter()
            .enumerate()
            .rev()
            .filter(|&(i, card)| {
                self.can_play(p, i) && (card.kind != Kind::DrawFour || !self.has_color(p, i))
            })
            .max_by_key(|&(_, card)| match (card.color, card.kind) {
                (_, Kind::DrawFour) => -30,
                (None, _) => -20,
                (Some(color), Kind::Number(n)) => counts[color as usize] * 3 + i32::from(n),
                (Some(color), _) => counts[color as usize] * 3 + special,
            })
            .map(|(i, _)| i);
        if let Some(i) = best {
            let announced = (self.random)(100) >= 18;
            return self.play(p, i, Some(self.best_color(p)), announced);
        }
        if self.phase == Phase::Drawn {
            self.pass(p)
        } else {
            self.draw(p)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Player::{Bot, Human};

    fn fixture() -> Uno<impl FnMut(usize) -> usize> {
        Uno::new(|_| 0)
    }

    #[test]
    fn deck_has_all_unique_cards() {
        let g = fixture();
        let mut ids: Vec<_> = g
            .deck
            .iter()
            .chain(&g.discard)
            .chain(g.hands.iter().flatten())
            .map(|card| card.id)
            .collect();
        ids.sort_unstable();
        assert_eq!(ids, (1..=108).collect::<Vec<_>>());
        assert_ne!(g.top().kind, Kind::DrawFour);
    }

    #[test]
    fn successful_challenge_penalizes_offender() {
        let mut g = fixture();
        g.turn = Human;
        g.phase = Phase::Turn;
        g.color = Some(Color::Red);
        g.hands[0] = vec![
            Card {
                id: 102,
                color: None,
                kind: Kind::DrawFour,
            },
            Card {
                id: 1,
                color: Some(Color::Red),
                kind: Kind::Number(0),
            },
        ];
        assert!(g.play(Human, 0, Some(Color::Blue), false));
        assert_eq!(g.phase(), Phase::Challenge);
        assert!(!g.resolve(Human, true));
        assert!(g.resolve(Bot, true));
        assert_eq!(g.hand(Human).len(), 5);
        assert_eq!((g.turn(), g.uno_risk()), (Bot, None));
    }

    #[test]
    fn only_drawn_card_can_be_played_after_drawing() {
        let mut g = fixture();
        g.turn = Human;
        g.phase = Phase::Turn;
        g.color = Some(Color::Red);
        g.hands[0] = vec![Card {
            id: 1,
            color: Some(Color::Red),
            kind: Kind::Number(0),
        }];
        g.deck.push(Card {
            id: 2,
            color: Some(Color::Red),
            kind: Kind::Number(1),
        });
        assert!(g.draw(Human));
        assert_eq!(g.phase(), Phase::Drawn);
        assert!(!g.can_play(Human, 0));
        assert!(g.can_play(Human, 1));
        assert!(g.pass(Human));
        assert_eq!(g.turn(), Bot);
    }

    #[test]
    fn bot_can_finish_rounds_and_keeps_card_count() {
        let mut seed = 42_u32;
        let mut g = Uno::new(move |n| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((u64::from(seed) * n as u64) >> 32) as usize
        });
        for _ in 0..10_000 {
            assert_eq!(
                g.deck.len() + g.discard.len() + g.hand(Human).len() + g.hand(Bot).len(),
                108
            );
            match g.phase() {
                Phase::MatchOver => {
                    assert!(g.score(g.winner().unwrap()) >= 500);
                    return;
                }
                Phase::RoundOver => g.new_round(),
                _ => assert!(g.ai(g.turn())),
            }
        }
        panic!("Pertandingan tidak selesai");
    }
}
