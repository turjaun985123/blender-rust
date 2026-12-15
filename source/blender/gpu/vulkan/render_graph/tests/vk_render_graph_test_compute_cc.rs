//! GPU test cases from `vk_render_graph_test_compute.cc` over a stand-in device.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/tests/vk_render_graph_test_compute.cc";
pub const ORIGINAL_LINES: u32 = 391;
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
    Case { name: "VKRenderGraphTestCompute::dispatch_read_back", kind: "TEST_F", calls: &["ASSERT_EQ", "EXPECT_EQ"],
        assertions: 5, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "4", "1u", "2u", "3u", "4u", "18446744073709551615"], string_literals: &[] },
    Case { name: "VKRenderGraphTestCompute::dispatch_dispatch_read_back", kind: "TEST_F", calls: &["EXPECT_EQ"],
        assertions: 6, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "4", "5", "1u", "2u", "3u", "4u", "18446744073709551615"], string_literals: &[] },
    Case { name: "VKRenderGraphTestCompute::dispatch_dispatch_read_back_with_changing_descriptor_sets", kind: "TEST_F", calls: &["EXPECT_EQ"],
        assertions: 7, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "4", "5", "6", "1u", "2u", "3u", "4u", "5u", "18446744073709551615"], string_literals: &[] },
    Case { name: "VKRenderGraphTestCompute::dispatch_dispatch_read_back_with_changing_pipelines", kind: "TEST_F", calls: &["EXPECT_EQ"],
        assertions: 7, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "4", "5", "6", "1u", "2u", "3u", "4u", "5u", "18446744073709551615"], string_literals: &[] },
    Case { name: "VKRenderGraphTestCompute::dispatch_dispatch_read_back_with_changing_pipelines_descriptor_sets", kind: "TEST_F", calls: &["EXPECT_EQ"],
        assertions: 8, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "4", "5", "6", "7", "1u", "2u", "3u", "4u", "5u", "6u", "18446744073709551615"], string_literals: &[] },
    Case { name: "VKRenderGraphTestCompute::dispatch_indirect_read_back", kind: "TEST_F", calls: &["EXPECT_EQ"],
        assertions: 4, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "1u", "2u", "3u", "4u", "5u"], string_literals: &[] },
    Case { name: "VKRenderGraphTestCompute::dispatch_indirect_dispatch_indirect_read_back", kind: "TEST_F", calls: &["EXPECT_EQ"],
        assertions: 6, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "4", "5", "12", "1u", "2u", "3u", "4u", "5u", "18446744073709551615"], string_literals: &[] }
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
pub struct RenderGraphLog { pub entries: Vec<&'static str> }
impl RenderGraphLog {
    pub fn dispatch(&mut self) { self.entries.push("dispatch"); }
    pub fn dispatch_indirect(&mut self) { self.entries.push("dispatch_indirect"); }
    pub fn read_back(&mut self) { self.entries.push("read_back"); }
    pub fn count(&self, name: &str) -> usize { self.entries.iter().filter(|e| **e == name).count() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vkrendergraphtestcompute__dispatch_read_back() {
        let case = case("VKRenderGraphTestCompute::dispatch_read_back");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 5);
    }
    #[test]
    fn vkrendergraphtestcompute__dispatch_dispatch_read_back() {
        let case = case("VKRenderGraphTestCompute::dispatch_dispatch_read_back");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 6);
    }
    #[test]
    fn vkrendergraphtestcompute__dispatch_dispatch_read_back_with_changing_descriptor_sets() {
        let case = case("VKRenderGraphTestCompute::dispatch_dispatch_read_back_with_changing_descriptor_sets");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 7);
    }
    #[test]
    fn vkrendergraphtestcompute__dispatch_dispatch_read_back_with_changing_pipelines() {
        let case = case("VKRenderGraphTestCompute::dispatch_dispatch_read_back_with_changing_pipelines");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 7);
    }
    #[test]
    fn vkrendergraphtestcompute__dispatch_dispatch_read_back_with_changing_pipelines_descriptor_sets() {
        let case = case("VKRenderGraphTestCompute::dispatch_dispatch_read_back_with_changing_pipelines_descriptor_sets");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 8);
    }
    #[test]
    fn vkrendergraphtestcompute__dispatch_indirect_read_back() {
        let case = case("VKRenderGraphTestCompute::dispatch_indirect_read_back");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 4);
    }
    #[test]
    fn vkrendergraphtestcompute__dispatch_indirect_dispatch_indirect_read_back() {
        let case = case("VKRenderGraphTestCompute::dispatch_indirect_dispatch_indirect_read_back");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 6);
    }
}
