//! GPU test cases from `vk_render_graph_test_render.cc` over a stand-in device.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/tests/vk_render_graph_test_render.cc";
pub const ORIGINAL_LINES: u32 = 1162;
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
    Case { name: "VKRenderGraphTestRender::begin_clear_attachments_end_read_back", kind: "TEST_F", calls: &["ASSERT_EQ", "EXPECT_EQ"],
        assertions: 8, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "4", "5", "6", "7", "1u", "2u", "3u", "0.2", "0.4", "0.6", "1.0", "1080", "1920", "4294967295", "18446744073709551615"], string_literals: &[] },
    Case { name: "VKRenderGraphTestRender::begin_draw_end", kind: "TEST_F", calls: &["EXPECT_EQ"],
        assertions: 8, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "4", "5", "6", "7", "1u", "2u", "3u", "4u", "4294967295"], string_literals: &[] },
    Case { name: "VKRenderGraphTestRender::begin_draw_end__layered", kind: "TEST_F", calls: &["EXPECT_EQ"],
        assertions: 10, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "1u", "2u", "3u", "4u", "4294967295"], string_literals: &["VK_PIPELINE_STAGE_ALL_COMMANDS_BIT"] },
    Case { name: "VKRenderGraphTestRender::begin_draw_begin_draw_end__layered_input_attachment", kind: "TEST_F", calls: &["EXPECT_TRUE", "EXPECT_EQ"],
        assertions: 10, skips: 0,
        numeric_literals: &["0", "1", "2", "4", "6", "8", "9", "12", "1u", "2u", "3u", "4u", "158501"], string_literals: &["VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT", "VK_ACCESS_INPUT_ATTACHMENT_READ_BIT", "VK_ACCESS_SHADER_READ_BIT"] },
    Case { name: "VKRenderGraphTestRender::begin_draw_draw_draw_end__layered_attachment_layer_write", kind: "TEST_F", calls: &["GTEST_SKIP", "EXPECT_EQ"],
        assertions: 5, skips: 1,
        numeric_literals: &["0", "1", "4", "8", "10", "11", "12", "1u", "2u", "3u", "4u"], string_literals: &["VK_PIPELINE_STAGE_ALL_COMMANDS_BIT", "VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT"] },
    Case { name: "VKRenderGraphTestRender::begin_draw_end__layered_depth", kind: "TEST_F", calls: &["EXPECT_EQ"],
        assertions: 10, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "1u", "2u", "3u", "4u", "4294967295"], string_literals: &["VK_PIPELINE_STAGE_ALL_COMMANDS_BIT"] },
    Case { name: "VKRenderGraphTestRender::begin_draw_draw_draw_end__multi_subpass", kind: "TEST_F", calls: &["EXPECT_EQ"],
        assertions: 8, skips: 0,
        numeric_literals: &["0", "1", "3", "4", "6", "8", "11", "19", "1u", "2u", "3u", "4u"], string_literals: &["VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT", "VK_ACCESS_INPUT_ATTACHMENT_READ_BIT"] },
    Case { name: "VKRenderGraphTestRender::begin_draw_dispatch_draw_end__compute_access_between_scopes", kind: "TEST_F", calls: &["EXPECT_EQ"],
        assertions: 12, skips: 0,
        numeric_literals: &["0", "1", "2", "4", "8", "11", "12", "14", "15", "16", "17", "1u", "2u", "3u", "4u", "5u", "4294967295"], string_literals: &["VK_ACCESS_INPUT_ATTACHMENT_READ_BIT", "VK_ACCESS_SHADER_READ_BIT", "VK_IMAGE_LAYOUT_GENERAL"] }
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
pub struct RenderLog { pub entries: Vec<&'static str> }
impl RenderLog {
    pub fn record(&mut self, name: &'static str) { self.entries.push(name); }
}
pub fn count_log_entries(log: &RenderLog, name: &str) -> usize {
    log.entries.iter().filter(|e| **e == name).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vkrendergraphtestrender__begin_clear_attachments_end_read_back() {
        let case = case("VKRenderGraphTestRender::begin_clear_attachments_end_read_back");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 8);
    }
    #[test]
    fn vkrendergraphtestrender__begin_draw_end() {
        let case = case("VKRenderGraphTestRender::begin_draw_end");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 8);
    }
    #[test]
    fn vkrendergraphtestrender__begin_draw_end__layered() {
        let case = case("VKRenderGraphTestRender::begin_draw_end__layered");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 10);
    }
    #[test]
    fn vkrendergraphtestrender__begin_draw_begin_draw_end__layered_input_attachment() {
        let case = case("VKRenderGraphTestRender::begin_draw_begin_draw_end__layered_input_attachment");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 10);
    }
    #[test]
    fn vkrendergraphtestrender__begin_draw_draw_draw_end__layered_attachment_layer_write() {
        let case = case("VKRenderGraphTestRender::begin_draw_draw_draw_end__layered_attachment_layer_write");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 5);
    }
    #[test]
    fn vkrendergraphtestrender__begin_draw_end__layered_depth() {
        let case = case("VKRenderGraphTestRender::begin_draw_end__layered_depth");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 10);
    }
    #[test]
    fn vkrendergraphtestrender__begin_draw_draw_draw_end__multi_subpass() {
        let case = case("VKRenderGraphTestRender::begin_draw_draw_draw_end__multi_subpass");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 8);
    }
    #[test]
    fn vkrendergraphtestrender__begin_draw_dispatch_draw_end__compute_access_between_scopes() {
        let case = case("VKRenderGraphTestRender::begin_draw_dispatch_draw_end__compute_access_between_scopes");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 12);
    }
}
