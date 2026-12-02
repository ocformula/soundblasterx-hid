# Test Vectors

Language-neutral JSON test vectors for validating `0x5A` (`CTSPP`) framing and `0x3A` lighting encoders/decoders without hardware attached.

## File Schema

Each `.json` file contains:

- `description`: Short summary of the vector set.
- `report_length` *(optional)*: Fixed HID report size (`64` bytes).
- `device` *(optional)*: Target device metadata (`vid`, `pid`, `led_count`).
- `vectors`: Array of test vector objects.

### Vector Entry Fields

- `name`: Unique snake_case identifier for the test vector.
- `direction`: `"host_to_device"` or `"device_to_host"`.
- `status`: Evidence status tag (e.g., `"HW-Verified"`, `"SDK-RE"`).
- `frames`: Array of one or more space-separated lowercase hex byte strings representing unpadded frames (`5A <cmd> <len> <payload...>`).
- Optional fields: `command`, `payload_hex`, `ack_for_command`, `ack_status`, `notes`.

## Wire Padding Rule

Every string in `frames` omits trailing `0x00` padding bytes. When transmitting over USB HID, each frame is right-padded with `0x00` to `64` bytes (plus any OS-required leading report ID `0x00` byte, such as on Windows/macOS `hidapi` or HidSharp).

## Validation

The `sbx-proto` integration test suite (`crates/sbx-proto/tests/test_vectors.rs`) parses these JSON files directly and verifies both frame round-tripping and `LightingCommand` byte output.
