// Minimal test to reproduce the repeated message encoded_len bug
use defiant::{Arena, Encode, MessageView};
use protobuf::test_messages::proto3::{TestAllTypesProto3, TestAllTypesProto3Builder};

fn main() {
    // Input from conformance test: \202\003\000\202\003\003\010\322\t
    // This is field 64 (repeated_nested_message):
    //   - Empty message (length 0)
    //   - Message with field 1 = 1234 (length 3: \010\322\t)

    let input: &[u8] = b"\x82\x03\x00\x82\x03\x03\x08\xD2\x09";

    let arena = Arena::new();

    // Decode
    let msg = match TestAllTypesProto3::from_buf(input, &arena) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Decode error: {:?}", e);
            return;
        }
    };

    // Debug the repeated field
    println!("Number of repeated_nested_message entries: {}", msg.repeated_nested_message.len());
    for (i, nested_msg) in msg.repeated_nested_message.iter().enumerate() {
        println!("  Message {}: a = {}", i, nested_msg.a);
        println!("    encoded_len: {}", nested_msg.encoded_len());
    }

    // Check encoded_len
    let calculated_len = msg.encoded_len();
    println!("Calculated encoded_len: {}", calculated_len);

    // Actually encode
    let encoded = msg.encode_to_vec();
    println!("Actual encoded length: {}", encoded.len());
    println!("Encoded bytes: {:02X?}", encoded);

    if calculated_len != encoded.len() {
        eprintln!("BUG: encoded_len ({}) != actual length ({})", calculated_len, encoded.len());
        std::process::exit(1);
    } else {
        println!("OK: lengths match");
    }
}
