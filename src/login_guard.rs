//! Keeps guessing the password slow.

use std::{
    collections::HashMap,
    net::{IpAddr, Ipv6Addr},
    sync::{Arc, Mutex, PoisonError},
    time::{Duration, Instant},
};

use loco_rs::{Error, Result, hash::verify_password};
use tokio::{sync::Semaphore, task::spawn_blocking};

/// Wrong passwords a visitor may send before the login closes for them.
const TRIES: u8 = 5;

/// How long it stays closed, and how long a wrong password is remembered.
const CLOSED_FOR: Duration = Duration::from_mins(15);

/// Checking a password takes about 20 MB of memory for a moment.
const CHECKS_AT_ONCE: usize = 2;

/// Visitors to remember, so that a flood of addresses cannot fill the memory.
const VISITORS: usize = 10_000;

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Right,
    Wrong,
    /// Too many wrong passwords. Nothing was checked.
    Closed {
        wait: Duration,
    },
}

#[derive(Clone)]
pub struct LoginGuard {
    tries: Arc<Mutex<HashMap<IpAddr, Tries>>>,
    checks: Arc<Semaphore>,
}

struct Tries {
    count: u8,
    forgotten: Instant,
}

impl Default for LoginGuard {
    fn default() -> Self {
        Self {
            tries: Arc::default(),
            checks: Arc::new(Semaphore::new(CHECKS_AT_ONCE)),
        }
    }
}

impl LoginGuard {
    /// Checks the password, unless this visitor was wrong too often.
    pub async fn check(
        &self,
        visitor: IpAddr,
        password: String,
        password_hash: String,
    ) -> Result<Verdict> {
        let visitor = network(visitor);
        let turn = Arc::clone(&self.checks)
            .acquire_owned()
            .await
            .map_err(Error::msg)?;
        // The try counts before the check, so passwords sent at the same moment all count. It counts
        // after the wait, so one that never got its turn does not.
        if let Err(wait) = self.count_try(visitor, Instant::now()) {
            return Ok(Verdict::Closed { wait });
        }

        // The turn moves along, because a check goes on even if the visitor hangs up.
        let is_right = spawn_blocking(move || {
            let is_right = verify_password(&password, &password_hash);
            drop(turn);
            is_right
        })
        .await
        .map_err(Error::msg)?;

        if is_right {
            self.lock().remove(&visitor);
            Ok(Verdict::Right)
        } else {
            Ok(Verdict::Wrong)
        }
    }

    /// Counts one try, or tells how long the visitor has to wait.
    fn count_try(&self, visitor: IpAddr, now: Instant) -> Result<(), Duration> {
        let mut all = self.lock();
        all.retain(|_, tries| tries.forgotten > now);
        if let Some(tries) = all.get(&visitor)
            && tries.count >= TRIES
        {
            return Err(tries.forgotten - now);
        }

        if all.len() >= VISITORS && !all.contains_key(&visitor) {
            forget_oldest(&mut all);
        }
        let tries = all.entry(visitor).or_insert(Tries {
            count: 0,
            forgotten: now,
        });
        tries.count += 1;
        tries.forgotten = now + CLOSED_FOR;
        Ok(())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<IpAddr, Tries>> {
        self.tries.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn forget_oldest(all: &mut HashMap<IpAddr, Tries>) {
    let oldest = all
        .iter()
        .min_by_key(|(_, tries)| tries.forgotten)
        .map(|(visitor, _)| *visitor);
    if let Some(oldest) = oldest {
        all.remove(&oldest);
    }
}

/// With IPv6 one visitor has a whole /64 network of addresses, so the network is what counts.
fn network(visitor: IpAddr) -> IpAddr {
    match visitor.to_canonical() {
        IpAddr::V6(address) => Ipv6Addr::from_bits(address.to_bits() & (u128::MAX << 64)).into(),
        address @ IpAddr::V4(_) => address,
    }
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use tokio::time::timeout;

    use super::*;

    const MINUTE: Duration = Duration::from_mins(1);

    /// The password "correct horse battery", with as little work as Argon2 allows.
    const HASH: &str = "$argon2id$v=19$m=8,t=1,p=1$b25seS1mb3ItdGVzdHM\
                        $V15WB2CdFOeTS5ONuQmm22QUKW1HAiR94H3dvuQXtAw";

    fn address(text: &str) -> IpAddr {
        text.parse().unwrap()
    }

    async fn check(guard: &LoginGuard, visitor: &str, password: &str) -> Verdict {
        guard
            .check(address(visitor), password.to_string(), HASH.to_string())
            .await
            .unwrap()
    }

    #[test]
    fn five_tries_close_the_login_for_fifteen_minutes() {
        let (guard, start) = (LoginGuard::default(), Instant::now());
        let visitor = address("203.0.113.7");
        for _ in 0..5 {
            assert_eq!(guard.count_try(visitor, start), Ok(()));
        }
        assert_eq!(
            guard.count_try(visitor, start + 5 * MINUTE),
            Err(10 * MINUTE)
        );
        assert_eq!(guard.count_try(visitor, start + 15 * MINUTE), Ok(()));
    }

    #[tokio::test]
    async fn a_closed_login_does_not_even_take_the_right_password() {
        let guard = LoginGuard::default();
        for _ in 0..5 {
            assert_eq!(check(&guard, "203.0.113.7", "wrong").await, Verdict::Wrong);
        }
        assert!(matches!(
            check(&guard, "203.0.113.7", "correct horse battery").await,
            Verdict::Closed { .. }
        ));
        assert_eq!(
            check(&guard, "203.0.113.8", "correct horse battery").await,
            Verdict::Right
        );
    }

    #[tokio::test]
    async fn the_right_password_clears_the_count() {
        let guard = LoginGuard::default();
        for _ in 0..4 {
            assert_eq!(check(&guard, "203.0.113.7", "wrong").await, Verdict::Wrong);
        }
        let right = check(&guard, "203.0.113.7", "correct horse battery").await;
        assert_eq!(right, Verdict::Right);
        for _ in 0..5 {
            assert_eq!(check(&guard, "203.0.113.7", "wrong").await, Verdict::Wrong);
        }
    }

    #[tokio::test]
    async fn a_password_that_never_got_its_turn_does_not_count() {
        let guard = LoginGuard::default();
        let turns = guard.checks.acquire_many(2).await.unwrap();
        for _ in 0..5 {
            let waiting = check(&guard, "203.0.113.7", "wrong");
            timeout(Duration::from_millis(1), waiting)
                .await
                .unwrap_err();
        }
        drop(turns);
        let right = check(&guard, "203.0.113.7", "correct horse battery").await;
        assert_eq!(right, Verdict::Right);
    }

    #[test]
    fn an_ipv6_network_is_one_visitor() {
        let home = network(address("2001:db8:1:2::1"));
        assert_eq!(network(address("2001:db8:1:2:aaaa:bbbb:cccc:dddd")), home);
        assert_ne!(network(address("2001:db8:1:3::1")), home);
    }

    #[test]
    fn an_ipv4_address_is_one_visitor_in_both_notations() {
        let visitor = address("203.0.113.7");
        assert_eq!(network(visitor), visitor);
        assert_eq!(network(address("::ffff:203.0.113.7")), visitor);
    }

    #[test]
    fn a_flood_of_addresses_pushes_out_the_oldest() {
        let (guard, now) = (LoginGuard::default(), Instant::now());
        let numbered = |number: u32| IpAddr::from(Ipv4Addr::from_bits(number));
        guard.lock().extend((0..).take(VISITORS).map(|number| {
            let forgotten = now + MINUTE + Duration::from_millis(number.into());
            (
                numbered(number),
                Tries {
                    count: 1,
                    forgotten,
                },
            )
        }));

        assert_eq!(guard.count_try(address("203.0.113.7"), now), Ok(()));
        let all = guard.lock();
        assert_eq!(all.len(), VISITORS);
        assert!(!all.contains_key(&numbered(0)));
        assert!(all.contains_key(&numbered(1)));
    }
}
