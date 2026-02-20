use std::sync::Arc;
use rand::random_range;
use tokio::sync::{broadcast, Mutex};
use tokio::time::{Duration, sleep};

struct RedButton;

#[tokio::main]
async fn main() {
    let secret = random_range(1..=30);
    println!("[app] Engine: generated secret == {}", secret);

    let redbutton = Arc::new(Mutex::new(Some(RedButton)));

    let (start_tx, _) = broadcast::channel::<()>(1);
    let (stop_tx, _) = broadcast::channel::<()>(1);

    let mut handles = Vec::new();

    for id in 1..=6 {
        let start_rx = start_tx.subscribe();
        let stop_rx = stop_tx.subscribe();
        let handle = tokio::spawn(player(
            id,
            secret,
            redbutton.clone(),
            stop_rx,
            start_rx,
            stop_tx.clone(),
        ));
        handles.push(handle);
    }

    for i in (1..=3).rev() {
        println!("[app] Engine: starting in {}...", i);
        sleep(Duration::from_secs(1)).await;
    }

    println!("[app] Engine: start!");
    let _ = start_tx.send(());

    for handle in handles {
        let _ = handle.await;
    }

    println!("[app] Engine: Game Over! Exit in 10 secs...");
    for i in (1..=10).rev() {
        println!("[app] Engine: exiting in {}...", i);
        sleep(Duration::from_secs(1)).await;
    }

    println!("[app] Engine: Bye!");
}

async fn check_guess(guess: u32, secret: u32, redbutton: Arc<Mutex<Option<RedButton>>>) -> Option<RedButton> {
    if guess == secret {
        let mut guard = redbutton.lock().await;
        guard.take()
    } else {
        None
    }
}

async fn player(
    id: u32,
    secret: u32,
    redbutton: Arc<Mutex<Option<RedButton>>>,
    mut stop_rx: broadcast::Receiver<()>,
    mut start_rx: broadcast::Receiver<()>,
    stop_tx: broadcast::Sender<()>,
) {
    let _ = start_rx.recv().await;

    loop {
        tokio::select! {
            _ = stop_rx.recv() => {
                return;
            }

            _ = sleep(Duration::from_secs(1)) => {
                let guess = random_range(1..=30);
                println!("[app] Player_{} guessed {}", id, guess);

                if let Some(_button) = check_guess(guess, secret, redbutton.clone()).await {
                    println!("[app] Player_{}: WIN, resolved secret=={}", id, secret);

                    for i in 1..=6 {
                        if i != id {
                            println!("[app] Player_{}: Kill Player_{}", id, i);
                        }
                    }

                    let _ = stop_tx.send(());

                    return;
                }
            }
        }
    }
}