use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

struct Election {
    candidates: Vec<&'static str>,
    ballots: Vec<Vec<usize>>,
}
impl Election {
    fn generate(seed: u32, voters: usize, candidates: Vec<&'static str>) -> Election {
        let mut state = seed.wrapping_mul(2654435761).wrapping_add(7);
        let mut next = |below: usize| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state >> 9) as usize % below
        };
        let ballots = (0..voters)
            .map(|voter| {
                let mut order: Vec<usize> = (0..candidates.len()).collect();
                for i in (1..order.len()).rev() {
                    let bias = if voter % 3 == 0 { 0 } else { next(i + 1) };
                    order.swap(i, bias);
                }
                order.truncate(1 + next(candidates.len()));
                order
            })
            .collect();
        Election { candidates, ballots }
    }
    fn plurality(&self) -> Vec<(usize, usize)> {
        let mut counts = vec![0; self.candidates.len()];
        self.ballots.iter().filter_map(|b| b.first()).for_each(|c| counts[*c] += 1);
        let mut ranked: Vec<(usize, usize)> = counts.into_iter().enumerate().collect();
        ranked.sort_by_key(|(candidate, votes)| (std::cmp::Reverse(*votes), *candidate));
        ranked
    }
    fn instant_runoff(&self) -> (Option<usize>, Vec<String>) {
        let mut eliminated: BTreeSet<usize> = BTreeSet::new();
        let mut rounds = Vec::new();
        loop {
            let mut counts: BTreeMap<usize, usize> = (0..self.candidates.len()).filter(|c| !eliminated.contains(c)).map(|c| (c, 0)).collect();
            let mut exhausted = 0;
            for ballot in &self.ballots {
                match ballot.iter().find(|c| !eliminated.contains(c)) {
                    Some(choice) => *counts.entry(*choice).or_default() += 1,
                    None => exhausted += 1,
                }
            }
            let active: usize = counts.values().sum();
            rounds.push(format!("{} (exhausted {exhausted})", counts.iter().map(|(c, n)| format!("{}={n}", self.candidates[*c])).collect::<Vec<_>>().join(" ")));
            let Some((&leader, &most)) = counts.iter().max_by_key(|(c, n)| (**n, std::cmp::Reverse(**c))) else { return (None, rounds) };
            if most * 2 > active || counts.len() <= 1 {
                return (Some(leader), rounds);
            }
            let Some((&loser, _)) = counts.iter().min_by_key(|(c, n)| (**n, std::cmp::Reverse(**c))) else { return (None, rounds) };
            eliminated.insert(loser);
        }
    }
    fn borda(&self) -> Vec<(usize, usize)> {
        let n = self.candidates.len();
        let mut points = vec![0; n];
        for ballot in &self.ballots {
            for (rank, candidate) in ballot.iter().enumerate() {
                points[*candidate] += n - rank;
            }
        }
        let mut ranked: Vec<(usize, usize)> = points.into_iter().enumerate().collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        ranked
    }
    fn pairwise(&self) -> (Vec<Vec<usize>>, Option<usize>) {
        let n = self.candidates.len();
        let mut wins = vec![vec![0usize; n]; n];
        for ballot in &self.ballots {
            let position = |c: usize| ballot.iter().position(|b| *b == c).unwrap_or(usize::MAX);
            for a in 0..n {
                for b in 0..n {
                    if a != b && position(a) < position(b) {
                        wins[a][b] += 1;
                    }
                }
            }
        }
        let condorcet = (0..n).find(|a| (0..n).all(|b| *a == b || wins[*a][b] > wins[b][*a]));
        (wins, condorcet)
    }
}
fn seats_dhondt(votes: &[(&str, u64)], seats: usize) -> BTreeMap<String, usize> {
    let mut allocation: BTreeMap<String, usize> = votes.iter().map(|(party, _)| (party.to_string(), 0)).collect();
    for _ in 0..seats {
        let winner = votes.iter().max_by(|a, b| {
            let (qa, qb) = (a.1 * (allocation[b.0] as u64 + 1), b.1 * (allocation[a.0] as u64 + 1));
            qa.cmp(&qb).then(b.0.cmp(a.0))
        });
        if let Some((party, _)) = winner {
            *allocation.entry(party.to_string()).or_default() += 1;
        }
    }
    allocation
}
fn percentages(counts: &[u64]) -> Vec<String> {
    let total: u64 = counts.iter().sum();
    if total == 0 {
        return counts.iter().map(|_| "0.0".to_string()).collect();
    }
    let exact: Vec<u64> = counts.iter().map(|c| c * 1000 * 1_000_000 / total).collect();
    let mut tenths: Vec<u64> = exact.iter().map(|e| e / 1_000_000).collect();
    let mut remainders: Vec<(u64, usize)> = exact.iter().enumerate().map(|(i, e)| (e % 1_000_000, i)).collect();
    remainders.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let missing = 1000 - tenths.iter().sum::<u64>();
    for (_, index) in remainders.into_iter().take(missing as usize) {
        tenths[index] += 1;
    }
    tenths.iter().map(|t| format!("{}.{}", t / 10, t % 10)).collect()
}

pub fn run(x: i32) -> String {
    let voters = [0usize, 1, 9, 100, 1001, 5000][x.rem_euclid(6) as usize];
    let election = Election::generate(x as u32, voters, vec!["Ada", "Björn", "Chloé", "Dmitri", "Élodie"]);
    let mut out = String::new();
    let plurality = election.plurality();
    let shares = percentages(&plurality.iter().map(|(_, n)| *n as u64).collect::<Vec<_>>());
    let _ = writeln!(out, "{voters} voters");
    for ((candidate, votes), share) in plurality.iter().zip(&shares) {
        let _ = writeln!(out, "{:<8}{votes:>6}{share:>7}% {}", election.candidates[*candidate], "▇".repeat(votes * 30 / voters.max(1)));
    }
    let (winner, rounds) = election.instant_runoff();
    let _ = writeln!(out, "instant runoff: {:?}\n  {}", winner.map(|w| election.candidates[w]), rounds.join("\n  "));
    let _ = writeln!(out, "borda: {:?}", election.borda().iter().map(|(c, p)| format!("{} {p}", election.candidates[*c])).collect::<Vec<_>>());
    let (wins, condorcet) = election.pairwise();
    let _ = writeln!(out, "pairwise: {wins:?}\ncondorcet winner: {:?}", condorcet.map(|c| election.candidates[c]));
    let parties = [("Rot", 34_512 + x.unsigned_abs() as u64 * 13), ("Blau", 28_790), ("Grün", 15_333), ("Gelb", 8_001), ("Lila", 7_999), ("Grau", 120)];
    let _ = writeln!(out, "seats: {:?} {:?} {:?}", seats_dhondt(&parties, 10), seats_dhondt(&parties, 101), seats_dhondt(&parties[..2], 3));
    let _ = writeln!(out, "shares: {:?} {:?} {:?} {:?}", percentages(&parties.map(|p| p.1)), percentages(&[1, 1, 1]), percentages(&[0, 0]), percentages(&[2, 1, 1, 1, 1, 1]));
    out
}
