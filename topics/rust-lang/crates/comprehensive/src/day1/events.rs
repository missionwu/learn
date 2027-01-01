//! Exercise: Elevator Events
//!
//! We will create a data structure to represent an event in an elevator control
//! system. It is up to you to define the types and functions to construct various
//! events. Use `#[derive(Debug)]` to allow the types to be formatted with `{:?}`.

#![allow(unused)]

/// An event in the elevator system that the controller must react to.
#[derive(Debug, PartialEq)]
enum Event {
    CarArrived(i32),
    CarDoorOpen,
    CarDoorClose,
    ButtonPressed(ButtonType),
}

/// A direction of travel.
#[derive(Debug, PartialEq)]
enum Direction {
    Up,
    Down,
}

/// Type of button pressed.
#[derive(Debug, PartialEq)]
enum ButtonType {
    LobbyCall(i32, Direction),
    CarFloor(i32),
}

/// The car has arrived on the given floor.
fn car_arrived(floor: i32) -> Event {
    Event::CarArrived(floor)
}

/// The car doors have opened.
fn car_door_opened() -> Event {
    Event::CarDoorOpen
}

/// The car doors have closed.
fn car_door_closed() -> Event {
    Event::CarDoorClose
}

/// A directional button was pressed in an elevator lobby on the given floor.
fn lobby_call_button_pressed(floor: i32, dir: Direction) -> Event {
    Event::ButtonPressed(ButtonType::LobbyCall(floor, dir))
}

/// A floor button was pressed in the elevator car.
fn car_floor_button_pressed(floor: i32) -> Event {
    Event::ButtonPressed(ButtonType::CarFloor(floor))
}

#[test]
fn test_elevator_events() {
    assert_eq!(
        lobby_call_button_pressed(0, Direction::Up),
        Event::ButtonPressed(ButtonType::LobbyCall(0, Direction::Up))
    );
    assert_eq!(car_arrived(0), Event::CarArrived(0));
    assert_eq!(car_door_opened(), Event::CarDoorOpen);
    assert_eq!(
        car_floor_button_pressed(3),
        Event::ButtonPressed(ButtonType::CarFloor(3))
    );
    assert_eq!(car_door_closed(), Event::CarDoorClose);
    assert_eq!(car_arrived(3), Event::CarArrived(3));
}
