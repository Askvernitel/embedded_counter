#![no_std]
#![no_main]

use core::pin::Pin;
use arduino_hal::Pins;
//use arduino_hal::port::mode::Output;
//use arduino_hal::port::Pin;
use panic_halt as _;
use ufmt::derive;

trait Screen{
    fn display(&self);
}
/*
      --A--
     |     |
     F     B
     |     |
      --G--
     |     |
     E     C
     |     |
      --D-- 
*/
#[derive(Clone,Copy)]
enum DPin{
    Pin7,
    Pin8,
    Pin9,
    Pin10,
    Pin11,
    Pin12,
    Pin13,
}

impl DPin{
    fn get_pin(pin:i32)->DPin{
        match pin{ 
            7=>DPin::Pin7,
            8=>DPin::Pin8,
            9=>DPin::Pin9,
            10=>DPin::Pin10,
            11=>DPin::Pin11,
            12=>DPin::Pin12,
            _=>DPin::Pin13,
        }
    }

}
#[derive(Clone,Copy)]
enum Segments{ 
    SegmentA(DPin),
    SegmentB(DPin),
    SegmentC(DPin),
    SegmentD(DPin),
    SegmentE(DPin),
    SegmentF(DPin),
    SegmentG(DPin),
}
impl Segments{ 

    fn get_pin(&self)->DPin{
        match self {
            Segments::SegmentA(pin) => *pin,
            Segments::SegmentB(pin) => *pin,
            Segments::SegmentC(pin) => *pin,
            Segments::SegmentD(pin) => *pin,
            Segments::SegmentE(pin) => *pin,
            Segments::SegmentF(pin) => *pin,
            Segments::SegmentG(pin) => *pin,
        }
    }
    
}

struct SegmentScreen{
    segments_config:SegmentsConfig,
    segments_actor:SegmentsActor,
    state:u16,
}

impl SegmentScreen{
    fn new(segments_config:SegmentsConfig, segments_actor:SegmentsActor, start_state:u16) -> SegmentScreen{
        SegmentScreen{segments_config, segments_actor, state:start_state}
    }

    fn set_state(&mut self, state:u16){
        self.state = state;
    }

    fn display_state(&mut self){
        match self.state {
            0 => self.display0(),
            1 => self.display1(),
            2 => self.display2(),
            3 => self.display3(),
            4 => self.display4(),
            5 => self.display5(),
            6 => self.display6(),
            7 => self.display7(),
            8 => self.display8(),
            9 => self.display9(),
            _ => self.display_error(),
        };
    }
    fn display0(&mut self){
        self.segments_actor.clear();

        self.segments_actor.toggle(self.segments_config.segment_a);
        self.segments_actor.toggle(self.segments_config.segment_b);
        self.segments_actor.toggle(self.segments_config.segment_c);
        self.segments_actor.toggle(self.segments_config.segment_d);
        self.segments_actor.toggle(self.segments_config.segment_e);
        self.segments_actor.toggle(self.segments_config.segment_f);
    }
    fn display1(&mut self){
        self.segments_actor.clear();

        self.segments_actor.toggle(self.segments_config.segment_b);
        self.segments_actor.toggle(self.segments_config.segment_c);
    }

    fn display2(&mut self){
        self.segments_actor.clear();

        self.segments_actor.toggle(self.segments_config.segment_a);
        self.segments_actor.toggle(self.segments_config.segment_b);
        self.segments_actor.toggle(self.segments_config.segment_d);
        self.segments_actor.toggle(self.segments_config.segment_e);
        self.segments_actor.toggle(self.segments_config.segment_g);
    }

    fn display3(&mut self){
        self.segments_actor.clear();

        self.segments_actor.toggle(self.segments_config.segment_a);
        self.segments_actor.toggle(self.segments_config.segment_b);
        self.segments_actor.toggle(self.segments_config.segment_c);
        self.segments_actor.toggle(self.segments_config.segment_d);
        self.segments_actor.toggle(self.segments_config.segment_g);

    }
    fn display4(&mut self){
        self.segments_actor.clear();

        self.segments_actor.toggle(self.segments_config.segment_b);
        self.segments_actor.toggle(self.segments_config.segment_c);
        self.segments_actor.toggle(self.segments_config.segment_f);
        self.segments_actor.toggle(self.segments_config.segment_g);

    }

    fn display5(&mut self){
        self.segments_actor.clear();

        self.segments_actor.toggle(self.segments_config.segment_a);
        self.segments_actor.toggle(self.segments_config.segment_c);
        self.segments_actor.toggle(self.segments_config.segment_d);
        self.segments_actor.toggle(self.segments_config.segment_f);
        self.segments_actor.toggle(self.segments_config.segment_g);

    }
    fn display6(&mut self){
        self.segments_actor.clear();

        self.segments_actor.toggle(self.segments_config.segment_a);
        self.segments_actor.toggle(self.segments_config.segment_c);
        self.segments_actor.toggle(self.segments_config.segment_d);
        self.segments_actor.toggle(self.segments_config.segment_e);
        self.segments_actor.toggle(self.segments_config.segment_f);
        self.segments_actor.toggle(self.segments_config.segment_g);
    }
    fn display7(&mut self){
        self.segments_actor.clear();

        self.segments_actor.toggle(self.segments_config.segment_a);
        self.segments_actor.toggle(self.segments_config.segment_b);
        self.segments_actor.toggle(self.segments_config.segment_c);
    }
    fn display8(&mut self){
        self.segments_actor.clear();

        self.segments_actor.toggle(self.segments_config.segment_a);
        self.segments_actor.toggle(self.segments_config.segment_b);
        self.segments_actor.toggle(self.segments_config.segment_c);
        self.segments_actor.toggle(self.segments_config.segment_d);
        self.segments_actor.toggle(self.segments_config.segment_e);
        self.segments_actor.toggle(self.segments_config.segment_f);
        self.segments_actor.toggle(self.segments_config.segment_g);
    }
    fn display9(&mut self){
        self.segments_actor.clear();

        self.segments_actor.toggle(self.segments_config.segment_a);
        self.segments_actor.toggle(self.segments_config.segment_b);
        self.segments_actor.toggle(self.segments_config.segment_c);
        self.segments_actor.toggle(self.segments_config.segment_d);
        self.segments_actor.toggle(self.segments_config.segment_f);
        self.segments_actor.toggle(self.segments_config.segment_g);


    }
    fn display_error(&mut self){
        self.segments_actor.clear();

        self.segments_actor.toggle(self.segments_config.segment_a);
        self.segments_actor.toggle(self.segments_config.segment_d);
        self.segments_actor.toggle(self.segments_config.segment_e);
        self.segments_actor.toggle(self.segments_config.segment_f);
        self.segments_actor.toggle(self.segments_config.segment_g);


    }

    fn clear_screen(&mut self){
        self.segments_actor.clear();
    }
}
struct SegmentsActor{
    pins_actor:PinsActor

}
impl SegmentsActor{ 
    fn new(pins_actor:PinsActor) -> Self{
        SegmentsActor { pins_actor }
    }
    fn clear(&mut self){
        self.pins_actor.clear();
    }
    fn toggle(&mut self, segment:Segments) {
        match segment {
            Segments::SegmentA(pin) => self.toggle_pin(pin),
            Segments::SegmentB(pin) => self.toggle_pin(pin),
            Segments::SegmentC(pin) => self.toggle_pin(pin),
            Segments::SegmentD(pin) => self.toggle_pin(pin),
            Segments::SegmentE(pin) => self.toggle_pin(pin),
            Segments::SegmentF(pin) => self.toggle_pin(pin),
            Segments::SegmentG(pin) => self.toggle_pin(pin),
            _=> (),
        }
    }

    fn toggle_pin(&mut self, pin:DPin){
        match pin {
            DPin::Pin7 => self.pins_actor.toggle7(),
            DPin::Pin8 => self.pins_actor.toggle8(), 
            DPin::Pin9 => self.pins_actor.toggle9(),
            DPin::Pin10 => self.pins_actor.toggle10(),
            DPin::Pin11 => self.pins_actor.toggle11(),
            DPin::Pin12 => self.pins_actor.toggle12(),
            DPin::Pin13 => self.pins_actor.toggle13(),
        }
    }
}

struct PinsActor{
    d7:arduino_hal::port::Pin<arduino_hal::port::mode::Output, arduino_hal::port::D7>,
    d8:arduino_hal::port::Pin<arduino_hal::port::mode::Output, arduino_hal::port::D8>,
    d9:arduino_hal::port::Pin<arduino_hal::port::mode::Output, arduino_hal::port::D9>,
    d10:arduino_hal::port::Pin<arduino_hal::port::mode::Output, arduino_hal::port::D10>,
    d11:arduino_hal::port::Pin<arduino_hal::port::mode::Output, arduino_hal::port::D11>,
    d12:arduino_hal::port::Pin<arduino_hal::port::mode::Output, arduino_hal::port::D12>,
    d13:arduino_hal::port::Pin<arduino_hal::port::mode::Output, arduino_hal::port::D13>,
}

impl PinsActor{

    fn new(pins:Pins) -> PinsActor{
        PinsActor{
            d7:pins.d7.into_output(),
            d8:pins.d8.into_output(),
            d9:pins.d9.into_output(),
            d10:pins.d10.into_output(),
            d11:pins.d11.into_output(),
            d12:pins.d12.into_output(),
            d13:pins.d13.into_output(),
        }
    }

    fn toggle7(&mut self){
        self.d7.toggle();
    }
    fn toggle8(&mut self){
        self.d8.toggle();
    }

    fn toggle9(&mut self){
        self.d9.toggle();
    }

    fn toggle10(&mut self){
        self.d10.toggle();
    }

    fn toggle11(&mut self){
        self.d11.toggle();
    }

    fn toggle12(&mut self){
        self.d12.toggle();
    }

    fn toggle13(&mut self){
        self.d13.toggle();
    }


    fn toggle_all(&mut self){
        self.toggle7();
        self.toggle8();
        self.toggle9();
        self.toggle10();
        self.toggle11();
        self.toggle12();
        self.toggle13();
    }
    fn clear(&mut self){
        self.d7.set_low();
        self.d8.set_low();
        self.d9.set_low();
        self.d10.set_low();
        self.d11.set_low();
        self.d12.set_low();
        self.d13.set_low();
    }
}

struct SegmentsConfig{ 
    segment_a:Segments,
    segment_b:Segments,
    segment_c:Segments,
    segment_d:Segments,
    segment_e:Segments,
    segment_f:Segments,
    segment_g:Segments,
}





#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);


    /*
      --A--
     |     |
     F     B
     |     |
      --G--
     |     |
     E     C
     |     |
      --D-- 
    A - 7
    B - 8
    C - 9
    D - 10
    E - 11
    F - 12
    G - 13
    */
    let segments_config = SegmentsConfig{
        segment_a:Segments::SegmentA(DPin::Pin7),
        segment_b:Segments::SegmentB(DPin::Pin8),
        segment_c:Segments::SegmentC(DPin::Pin9),
        segment_d:Segments::SegmentD(DPin::Pin10),
        segment_e:Segments::SegmentE(DPin::Pin11),
        segment_f:Segments::SegmentF(DPin::Pin12),
        segment_g:Segments::SegmentG(DPin::Pin13),

    };
    let pins_actor = PinsActor::new(pins);
    let segments_actor = SegmentsActor::new(pins_actor);

    let mut segment_screen = SegmentScreen::new(segments_config, segments_actor, 0);
    let mut cur_state = 0;
    
    loop {
        segment_screen.set_state(cur_state % 10);
        segment_screen.display_state();
        cur_state+=1;
        arduino_hal::delay_ms(1000);
        //segment_screen.clear_screen();
        arduino_hal::delay_ms(1000);
    }
}
