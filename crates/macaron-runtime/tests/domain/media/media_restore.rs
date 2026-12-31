use assets::{Gap, Kind, Position, Slot};
use base64::{engine::general_purpose::STANDARD, Engine};
use macaron_runtime::media_restore::*;
use macaron_runtime::{assets, objects, storage};
use objects::{AssetRef, ObjectRef};
use storage::{Memory, ObjectStore};

fn sample(bytes: &[u8]) -> (Memory, Vec<Turn>, Vec<Slot>) {
    let mut store = Memory::default();
    let mut history = vec![];
    let mut slots = vec![];
    for (thread, missing) in [("parent", false), ("fork", true), ("third", false)] {
        let position = Position {
            thread: thread.into(),
            turn: "same".into(),
            item: "private-item".into(),
            pointer: "/content/2/path".into(),
            source_key: Some(thread.into()),
            kind: Kind::LocalImage,
        };
        let placeholder = png(1);
        let bytes = if missing {
            placeholder.as_slice()
        } else {
            bytes
        };
        let blob = ObjectRef::seal(bytes);
        store.put(&blob.key(), bytes).unwrap();
        let location = serde_json::to_string(&position).unwrap();
        slots.push(Slot {
            position: position.clone(),
            result: Ok(AssetRef {
                location,
                blob: blob.clone(),
            }),
        });
        history.push(Turn {
            thread: thread.into(),
            turn: "same".into(),
            images: vec![Expected {
                position,
                blob,
                missing,
            }],
        });
    }
    slots.reverse();
    (store, history, slots)
}

fn png(width: u32) -> Vec<u8> {
    let mut out = std::io::Cursor::new(vec![]);
    image::RgbImage::new(width, 1)
        .write_to(&mut out, image::ImageFormat::Png)
        .unwrap();
    out.into_inner()
}

#[derive(Default)]
struct Host {
    live: Vec<Batch>,
    writes: usize,
    opens: std::cell::Cell<usize>,
}

struct Stage<'a>(&'a mut Host, Vec<Batch>, u8);
impl Target for Stage<'_> {
    fn check(&self, _: &[Batch]) -> Result<(), Error> {
        match self.2 {
            1 => Err(Error::Denied),
            2 => Err(Error::Conversion),
            _ => Ok(()),
        }
    }
    fn inject(&mut self, batches: &[Batch]) -> Result<(), Error> {
        self.0.writes += 1;
        self.1 = batches.to_vec();
        let image = &mut self.1[0].images[0];
        match self.2 {
            3 => image.origin.source_key = None,
            4 => {
                image.image_url.pop();
            }
            5 => image.origin.pointer.clear(),
            6 => image.missing = !image.missing,
            7 => self.1.reverse(),
            8 => return Err(Error::Unavailable),
            _ => (),
        }
        Ok(())
    }
    fn reopen(&self) -> Result<Vec<Batch>, Error> {
        self.0.opens.set(self.0.opens.get() + 1);
        Ok(self.1.clone())
    }
    fn publish(self) -> Result<(), Error> {
        self.0.live = self.1;
        if self.2 == 9 {
            return Err(Error::PublishUnknown);
        }
        Ok(())
    }
}

#[test]
fn fork_revert_and_move_again() {
    let bytes = png(2);
    let (store, history, slots) = sample(&bytes);
    let mut host = Host::default();
    for n in [2, 1, 2, 3, 3] {
        restore(
            macaron_adapters::PLATFORM,
            &store,
            &history[..n],
            &slots,
            Stage(&mut host, vec![], 0),
        )
        .unwrap();
        assert_eq!(host.live.len(), n);
        for (batch, turn) in host.live.iter().zip(&history) {
            assert_eq!(batch.thread, turn.thread);
            assert_eq!(batch.images.len(), 1);
            let img = &batch.images[0];
            assert_eq!(img.origin, turn.images[0].position);
            assert_eq!(img.missing, turn.thread == "fork");
            assert_eq!(
                STANDARD
                    .decode(
                        img.image_url
                            .strip_prefix("data:image/png;base64,")
                            .unwrap()
                    )
                    .unwrap(),
                if img.missing { png(1) } else { bytes.clone() }
            );
        }
    }
    assert_eq!((host.writes, host.opens.get()), (5, 5));
}

#[test]
fn preflight_and_reopen_protect_existing_destination() {
    let (store, history, slots) = sample(&png(2));
    let original = prepare(macaron_adapters::PLATFORM, &store, &history[..1], &slots).unwrap();
    let mut host = Host {
        live: original.clone(),
        ..Host::default()
    };
    for fault in 1..=8 {
        let expected = match fault {
            1 => Error::Denied,
            2 => Error::Conversion,
            8 => Error::Unavailable,
            _ => Error::Readback,
        };
        assert_eq!(
            restore(
                macaron_adapters::PLATFORM,
                &store,
                &history,
                &slots,
                Stage(&mut host, vec![], fault)
            ),
            Err(expected)
        );
        assert!(host.live == original);
    }
    assert_eq!((host.writes, host.opens.get()), (6, 5));
}

#[test]
fn archive_errors_never_inject_or_create_placeholders() {
    for fault in 0..10 {
        let (mut store, mut history, mut slots) =
            sample(if fault == 0 { b"bad".to_vec() } else { png(2) }.as_slice());
        let p = &mut history[2].images[0];
        match fault {
            0 => (),
            1 => slots[0].result = Err(Gap::Eligible404),
            2 => slots[0].result = Err(Gap::Denied),
            3 => slots[0].result.as_mut().unwrap().location.clear(),
            4 => p.blob = ObjectRef::seal(b"wrong"),
            5 => store = Memory::default(),
            6 => p.position.source_key = None,
            7 => {
                slots.remove(0);
            }
            8 => history.push(history[0].clone()),
            _ => p.position.pointer = "/content/02/path".into(),
        }
        let before = store.object_count().unwrap();
        let mut host = Host::default();
        let err = restore(
            macaron_adapters::PLATFORM,
            &store,
            &history,
            &slots,
            Stage(&mut host, vec![], 0),
        )
        .unwrap_err();
        assert!(!format!("{err:?}").contains("private-item"));
        assert_eq!(host.writes, 0);
        assert!(host.live.is_empty());
        assert_eq!(store.object_count().unwrap(), before);
    }
}

#[test]
fn uncertain_ack_is_not_replayed() {
    let (store, history, slots) = sample(&png(2));
    let mut host = Host::default();
    assert_eq!(
        restore(
            macaron_adapters::PLATFORM,
            &store,
            &history,
            &slots,
            Stage(&mut host, vec![], 9)
        ),
        Err(Error::PublishUnknown)
    );
    assert_eq!(host.writes, 1);
    assert!(host.live == prepare(macaron_adapters::PLATFORM, &store, &history, &slots).unwrap());
}
