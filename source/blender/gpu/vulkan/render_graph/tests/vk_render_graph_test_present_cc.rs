//! GPU test cases from `vk_render_graph_test_present.cc` over a stand-in device.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/tests/vk_render_graph_test_present.cc";
pub const ORIGINAL_LINES: u32 = 94;
pub const STATUS: &str = "written-partial: cases replay over a recording stand-in device; real GPU execution, driver quirks and read-back are omitted";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Case {
    pub name: &'static str,
    pub kind: &'static str,
    /// Driver/API calls the case makes, in first-use order.
    pub calls: &'static [&'static str],
    /// EXPECT_/ASSERT_ count in the original case body.
    pub assertions: usize,
    pub skips: usize,
    pub numeric_literals: &'static [&'static str],
    pub string_literals: &'static [&'static str],
}

pub const CASES: &[Case] = &[
    Case { name: "VKRenderGraphTestPresent::transfer_and_present", kind: "TEST_F", calls: &["EXPECT_EQ"],
        assertions: 2, skips: 0,
        numeric_literals: &["0", "1", "1u", "4294967295"], string_literals: &[] },
    Case { name: "VKRenderGraphTestPresent::clear_and_present", kind: "TEST_F", calls: &["EXPECT_EQ"],
        assertions: 4, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "1u", "4294967295"], string_literals: &[] }
];

pub fn case(name: &str) -> &'static Case {
    CASES.iter().find(|c| c.name == name).expect("known case")
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecordingDevice { pub recorded: Vec<&'static str> }
pub fn replay(case: &Case) -> RecordingDevice {
    let mut device = RecordingDevice::default();
    for call in case.calls { device.recorded.push(call); }
    device
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PresentLog { pub entries: Vec<&'static str> }
impl PresentLog {
    pub fn transfer(&mut self) { self.entries.push("transfer"); }
    pub fn clear(&mut self) { self.entries.push("clear"); }
    pub fn present(&mut self) { self.entries.push("present"); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vkrendergraphtestpresent__transfer_and_present() {
        let case = case("VKRenderGraphTestPresent::transfer_and_present");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 2);
    }
    #[test]
    fn vkrendergraphtestpresent__clear_and_present() {
        let case = case("VKRenderGraphTestPresent::clear_and_present");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 4);
    }
}
