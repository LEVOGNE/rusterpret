use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct AccountId(u32);
#[derive(Debug, Clone, PartialEq)]
struct Entry {
    sequence: u64,
    account: AccountId,
    cents: i64,
    memo: String,
}
#[derive(Debug)]
enum LedgerError {
    UnknownAccount(AccountId),
    Insufficient { account: AccountId, balance: i64, needed: i64 },
    Frozen(AccountId),
    Command { line: usize, source: Box<dyn Error> },
    Amount(ParseIntError),
    Limit { limit: i64, attempted: i64 },
}
impl fmt::Display for LedgerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LedgerError::UnknownAccount(id) => write!(f, "account {} does not exist", id.0),
            LedgerError::Insufficient { account, balance, needed } => write!(f, "account {} has {balance} but needs {needed}", account.0),
            LedgerError::Frozen(id) => write!(f, "account {} is frozen", id.0),
            LedgerError::Command { line, .. } => write!(f, "command on line {line} failed"),
            LedgerError::Amount(_) => f.write_str("the amount is not a whole number of cents"),
            LedgerError::Limit { limit, attempted } => write!(f, "{attempted} is over the limit of {limit}"),
        }
    }
}
impl Error for LedgerError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            LedgerError::Command { source, .. } => Some(source.as_ref()),
            LedgerError::Amount(source) => Some(source),
            _ => None,
        }
    }
}
impl From<ParseIntError> for LedgerError {
    fn from(error: ParseIntError) -> Self {
        LedgerError::Amount(error)
    }
}
#[derive(Debug, Default, Clone)]
struct Account {
    owner: String,
    balance: i64,
    overdraft: i64,
    frozen: bool,
}
#[derive(Default)]
struct Ledger {
    accounts: BTreeMap<AccountId, Account>,
    entries: Vec<Entry>,
    sequence: u64,
}
impl Ledger {
    fn open(&mut self, owner: &str, overdraft: i64) -> AccountId {
        let id = AccountId(1000 + self.accounts.len() as u32);
        self.accounts.insert(id, Account { owner: owner.to_string(), overdraft, ..Default::default() });
        id
    }
    fn post(&mut self, account: AccountId, cents: i64, memo: &str) -> Result<i64, LedgerError> {
        let state = self.accounts.get_mut(&account).ok_or(LedgerError::UnknownAccount(account))?;
        if state.frozen {
            return Err(LedgerError::Frozen(account));
        }
        if cents.abs() > 1_000_000_00 {
            return Err(LedgerError::Limit { limit: 1_000_000_00, attempted: cents });
        }
        if state.balance + cents < -state.overdraft {
            return Err(LedgerError::Insufficient { account, balance: state.balance, needed: -cents });
        }
        state.balance += cents;
        self.sequence += 1;
        self.entries.push(Entry { sequence: self.sequence, account, cents, memo: memo.to_string() });
        Ok(state.balance)
    }
    fn transfer(&mut self, from: AccountId, to: AccountId, cents: i64, memo: &str) -> Result<(), LedgerError> {
        let checkpoint = (self.entries.len(), self.sequence);
        let result = self.post(from, -cents, &format!("{memo} → {}", to.0)).and_then(|_| self.post(to, cents, &format!("{memo} ← {}", from.0)));
        if result.is_err() {
            for entry in self.entries.drain(checkpoint.0..).rev() {
                if let Some(account) = self.accounts.get_mut(&entry.account) {
                    account.balance -= entry.cents;
                }
            }
            self.sequence = checkpoint.1;
        }
        result.map(|_| ())
    }
    fn execute(&mut self, script: &str) -> Vec<Result<String, LedgerError>> {
        script
            .lines()
            .enumerate()
            .filter(|(_, line)| !line.trim().is_empty())
            .map(|(index, line)| {
                self.command(line).map_err(|source| LedgerError::Command { line: index + 1, source })
            })
            .collect()
    }
    fn command(&mut self, line: &str) -> Result<String, Box<dyn Error>> {
        let words: Vec<&str> = line.split_whitespace().collect();
        let account = |text: &str| -> Result<AccountId, Box<dyn Error>> { Ok(AccountId(text.parse()?)) };
        let amount = |text: &str| -> Result<i64, LedgerError> { Ok(text.parse::<i64>()?) };
        match words.as_slice() {
            ["deposit", id, cents, memo @ ..] => Ok(format!("balance {}", self.post(account(id)?, amount(cents)?, &memo.join(" "))?)),
            ["withdraw", id, cents, memo @ ..] => Ok(format!("balance {}", self.post(account(id)?, -amount(cents)?, &memo.join(" "))?)),
            ["transfer", from, to, cents, memo @ ..] => {
                self.transfer(account(from)?, account(to)?, amount(cents)?, &memo.join(" "))?;
                Ok("transferred".to_string())
            }
            ["freeze", id] => {
                let id = account(id)?;
                self.accounts.get_mut(&id).ok_or(LedgerError::UnknownAccount(id))?.frozen = true;
                Ok(format!("{} frozen", id.0))
            }
            ["interest", basis_points] => {
                let rate: i64 = basis_points.parse()?;
                let credits: Vec<(AccountId, i64)> = self.accounts.iter().filter(|(_, a)| a.balance > 0 && !a.frozen).map(|(id, a)| (*id, (a.balance * rate + 5000) / 10_000)).collect();
                let mut total = 0;
                for (id, cents) in credits {
                    self.post(id, cents, "interest")?;
                    total += cents;
                }
                Ok(format!("interest {total}"))
            }
            [] => Err("empty command".into()),
            [other, ..] => Err(format!("unknown command {other:?}").into()),
        }
    }
    fn statement(&self) -> String {
        let mut out = String::new();
        for (id, account) in &self.accounts {
            let entries: Vec<&Entry> = self.entries.iter().filter(|e| e.account == *id).collect();
            out.push_str(&format!("{} {:<10} {:>12} {}{}\n", id.0, account.owner, account.balance, if account.frozen { "frozen " } else { "" }, entries.len()));
            let mut running = 0;
            for entry in entries.iter().rev().take(4).rev() {
                running += entry.cents;
                out.push_str(&format!("    #{:<3} {:>+10} {:>10}  {}\n", entry.sequence, entry.cents, running, entry.memo));
            }
        }
        let total: i64 = self.accounts.values().map(|a| a.balance).sum();
        let posted: i64 = self.entries.iter().map(|e| e.cents).sum();
        out + &format!("total {total}, posted {posted}, consistent {}", total == posted)
    }
}

pub fn run(x: i32) -> String {
    let mut ledger = Ledger::default();
    let (ada, ben, cho) = (ledger.open("Ada", 0), ledger.open("Björn", 50_000), ledger.open("Chloé", 0));
    let script = format!(
        "deposit {a} 100000 Gehalt\ndeposit {b} 2500 Geschenk\ntransfer {a} {b} 30000 Miete März\ntransfer {b} {c} 90000 zu viel\ntransfer {b} {c} 80000 Darlehen\nwithdraw {c} 80001 Auto\nwithdraw {c} 500 Kaffee\nfreeze {c}\ntransfer {a} {c} 100 an gesperrt\ndeposit 9999 5 niemand\ndeposit {a} 12,50 Komma\ndeposit {a} 99999999999 riesig\ndeposit abc 5\ninterest {rate}\nfly {a}\n\ntransfer {a} {a} 1 an sich selbst\nwithdraw {a} {big}\n",
        a = ada.0,
        b = ben.0,
        c = cho.0,
        rate = 125 + x.rem_euclid(400),
        big = 60_000 + x.rem_euclid(3) * 10_000
    );
    let results = ledger.execute(&script);
    let mut out: Vec<String> = results
        .iter()
        .map(|result| match result {
            Ok(text) => format!("ok: {text}"),
            Err(error) => {
                let mut chain = vec![error.to_string()];
                let mut source = error.source();
                while let Some(inner) = source {
                    chain.push(inner.to_string());
                    source = inner.source();
                }
                format!("error: {}", chain.join(" ← "))
            }
        })
        .collect();
    out.push(ledger.statement());
    out.join("\n")
}
