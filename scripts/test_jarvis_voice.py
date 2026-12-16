import unittest
from types import SimpleNamespace

from jarvis_voice import OS_TOOLS, ask_jarvis, resolve_tool_call


class JarvisToolTests(unittest.TestCase):
    def test_allowed_tool_maps_to_fixed_uart_command(self):
        self.assertEqual(resolve_tool_call("get_status", "{}"), "status")
        self.assertEqual(resolve_tool_call("get_diagnostics", "{}"), "diagnostics")

    def test_unknown_tool_is_denied(self):
        self.assertTrue(resolve_tool_call("run_shell", "{}").startswith("Denied:"))

    def test_tool_arguments_cannot_inject_commands(self):
        self.assertTrue(resolve_tool_call("get_status", '{"command":"reboot"}').startswith("Denied:"))
        self.assertTrue(resolve_tool_call("get_status", "not-json").startswith("Denied:"))

    def test_every_registered_tool_has_no_user_parameters(self):
        for name in OS_TOOLS:
            self.assertEqual(resolve_tool_call(name, "{}"), OS_TOOLS[name][0])

    def test_conversation_executes_allowed_tool_then_returns_model_reply(self):
        tool_call = SimpleNamespace(
            type="function_call",
            name="get_status",
            arguments="{}",
            call_id="call-status",
            model_dump=lambda: {"type": "function_call", "name": "get_status", "call_id": "call-status"},
        )
        final_message = SimpleNamespace(type="message", model_dump=lambda: {"type": "message"})
        responses = iter([
            SimpleNamespace(output=[tool_call], output_text=""),
            SimpleNamespace(output=[final_message], output_text="HsnxOS is operational."),
        ])

        class FakeResponses:
            def create(self, **_kwargs):
                return next(responses)

        class FakeGuest:
            called = None

            def command(self, command):
                self.called = command
                return "[STATUS] HsnxOS operational"

        guest = FakeGuest()
        answer = ask_jarvis(SimpleNamespace(responses=FakeResponses()), guest, [], "How is the OS?", "test-model")
        self.assertEqual(guest.called, "status")
        self.assertEqual(answer, "HsnxOS is operational.")


if __name__ == "__main__":
    unittest.main()
