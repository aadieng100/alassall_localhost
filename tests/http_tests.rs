// // tests/http_tests.rs

// use localhost::http::request::HttpRequest;

// #[test]
// fn test_parse_http_request() {
//     let request_str =
//         "GET /index.html HTTP/1.1\r\nHost: localhost\r\nContent-Length: 10\r\n\r\nHello";

//     match HttpRequest::parse(request_str) {
//         Ok(request) => {
//             assert_eq!(request.method, "GET");
//             assert_eq!(request.path, "/index.html");
//             assert_eq!(request.version, "HTTP/1.1");
//             assert_eq!(request.headers.get("Host"), Some(&"localhost".to_string()));
//             assert_eq!(request.body, Some("Hello".to_string()));
//         }
//         Err(_) => panic!("Failed to parse HTTP request"),
//     }
// }

// // tests/http_tests.rs

// #[test]
// fn test_create_http_response() {
//     let mut response = HttpResponse::new("HTTP/1.1", 200, "OK",false);
//     response.set_header("Content-Type", "text/html");
//     response.set_body("<html><body>Hello</body></html>");

//     let expected_response =
//         "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\n\r\n<html><body>Hello</body></html>";
//     assert_eq!(response.to_string(), expected_response);
// }

// // tests/http_tests.rs

// use localhost::http::status::StatusCode;

// #[test]
// fn test_status_code_reason_phrase() {
//     assert_eq!(StatusCode::Ok.reason_phrase(), "OK");
//     assert_eq!(StatusCode::BadRequest.reason_phrase(), "Bad Request");
//     assert_eq!(StatusCode::NotFound.reason_phrase(), "Not Found");
//     assert_eq!(
//         StatusCode::InternalServerError.reason_phrase(),
//         "Internal Server Error"
//     );
// }
