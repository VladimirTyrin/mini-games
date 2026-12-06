//! Building and encoding a snapshot reuses the member's arrays and frame buffer: once they have
//! grown to a view's size, and the frame before was sent and let go, a snapshot allocates nothing.
#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use mg_amoebae::tuning::{MAP_SIDE, MAX_PEOPLE};
use mg_amoebae::{PlayerSlot, World, WorldPoint};
use mg_protocol::proto;
use prost::bytes::BytesMut;

use super::snapshot;

fn amoebae_frame() -> proto::WorldFrame {
    proto::WorldFrame {
        tick: 0,
        place: 0,
        game: Some(proto::world_frame::Game::Amoebae(Default::default())),
    }
}

fn amoebae(frame: &mut proto::WorldFrame) -> &mut proto::AmoebaeSnapshot {
    match &mut frame.game {
        Some(proto::world_frame::Game::Amoebae(snapshot)) => snapshot,
        None => panic!("an Amoebae frame"),
    }
}

struct CountingAllocator;

thread_local! {
    // Per thread: the other unit tests run alongside on their own threads.
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

// SAFETY: forwards to the system allocator unchanged; only counts calls.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.with(|count| count.set(count.get() + 1));
        // SAFETY: the caller upholds `GlobalAlloc::alloc`'s contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: the caller upholds `GlobalAlloc::dealloc`'s contract.
        unsafe { System.dealloc(pointer, layout) }
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCATIONS.with(|count| count.set(count.get() + 1));
        // SAFETY: the caller upholds `GlobalAlloc::realloc`'s contract.
        unsafe { System.realloc(pointer, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

fn allocations() -> usize {
    ALLOCATIONS.with(Cell::get)
}

#[test]
fn a_snapshot_reuses_its_arrays_and_buffer() {
    let mut world = World::new(3);
    let people: Vec<PlayerSlot> = (0..MAX_PEOPLE)
        .map(|_| world.join_person().unwrap())
        .collect();
    let mut frames: Vec<proto::WorldFrame> = people.iter().map(|_| amoebae_frame()).collect();
    let mut buffers: Vec<BytesMut> = people
        .iter()
        .map(|_| BytesMut::with_capacity(snapshot::FRAME_BUFFER_BYTES))
        .collect();
    let mut bytes = 0usize;
    for tick in 0..200u32 {
        for (number, &slot) in people.iter().enumerate() {
            let angle = (tick as f32 / 100.0 + number as f32) * std::f32::consts::TAU;
            world.set_target(
                slot,
                WorldPoint::new(
                    MAP_SIDE * 0.5 + angle.cos() * MAP_SIDE * 0.4,
                    MAP_SIDE * 0.5 + angle.sin() * MAP_SIDE * 0.4,
                ),
            );
        }
        world.step();
        world.clear_events();
        for ((slot, frame), buffer) in people.iter().zip(&mut frames).zip(&mut buffers) {
            let area = world.status_of(*slot).unwrap().view;
            // The first pass grows whatever this view needs; its frame is sent and dropped...
            snapshot::fill(&world, area, Some(*slot), amoebae(frame));
            drop(snapshot::encode_frame(frame, buffer).unwrap());
            // ...so the second, of the same size, reuses everything.
            let before = allocations();
            snapshot::fill(&world, area, Some(*slot), amoebae(frame));
            let encoded = snapshot::encode_frame(frame, buffer).unwrap();
            assert_eq!(allocations(), before, "tick {tick}");
            bytes += encoded.len();
        }
    }
    assert!(bytes > 0);
}

#[test]
fn a_frame_still_queued_keeps_its_bytes() {
    let world = World::new(5);
    let mut frame = amoebae_frame();
    let area = mg_amoebae::ViewArea {
        center: WorldPoint::new(MAP_SIDE * 0.5, MAP_SIDE * 0.5),
        half_side: 1000.0,
    };
    let mut buffer = BytesMut::with_capacity(snapshot::FRAME_BUFFER_BYTES);
    snapshot::fill(&world, area, None, amoebae(&mut frame));
    let queued = snapshot::encode_frame(&frame, &mut buffer).unwrap();
    let copy = queued.to_vec();
    let next = snapshot::encode_frame(&frame, &mut buffer).unwrap();
    assert_eq!(
        queued.as_ref(),
        copy.as_slice(),
        "the next frame does not write over it"
    );
    assert_eq!(next, queued);
}

#[test]
fn a_whole_map_view_shows_everything() {
    let world = World::new(4);
    let mut snapshot = proto::AmoebaeSnapshot::default();
    let close = mg_amoebae::ViewArea {
        center: WorldPoint::new(MAP_SIDE * 0.5, MAP_SIDE * 0.5),
        half_side: 1000.0,
    };
    snapshot::fill(&world, close, None, &mut snapshot);
    assert!(!snapshot.food_x.is_empty());
    let whole = mg_amoebae::ViewArea {
        half_side: MAP_SIDE * 0.75,
        ..close
    };
    snapshot::fill(&world, whole, None, &mut snapshot);
    assert!(snapshot.food_x.len() > 1000, "the food of the whole map");
    assert!(!snapshot.virus_x.is_empty());
    assert!(snapshot.own.is_none());
}
