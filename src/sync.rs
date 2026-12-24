use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

const fios: usize = 4;

pub fn trava<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Clone, Default)]
pub struct vez {
    n: Arc<AtomicU64>,
}

impl vez {
    pub fn avanca(&self) -> u64 {
        self.n.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub fn atual(&self) -> u64 {
        self.n.load(Ordering::SeqCst)
    }
}

pub fn juntos<T: Sync, R: Send>(itens: &[T], faz: impl Fn(usize, &T) -> R + Sync) -> Vec<R> {
    let prox = AtomicUsize::new(0);
    let feitos = Mutex::new(Vec::with_capacity(itens.len()));
    thread::scope(|s| {
        for _ in 0..fios.min(itens.len()) {
            s.spawn(|| loop {
                let i = prox.fetch_add(1, Ordering::Relaxed);
                let Some(item) = itens.get(i) else { break };
                let feito = faz(i, item);
                trava(&feitos).push((i, feito));
            });
        }
    });
    let mut feitos = feitos.into_inner().unwrap_or_else(PoisonError::into_inner);
    feitos.sort_unstable_by_key(|(i, _)| *i);
    feitos.into_iter().map(|(_, feito)| feito).collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::time::Duration;

    #[test]
    fn mantem_a_ordem() {
        let itens: Vec<usize> = (0..40).collect();
        let somas = juntos(&itens, |i, item| {
            thread::sleep(Duration::from_millis((40 - *item as u64) % 5));
            i + item
        });
        assert_eq!(somas, itens.iter().map(|item| item * 2).collect::<Vec<_>>());
    }
}
