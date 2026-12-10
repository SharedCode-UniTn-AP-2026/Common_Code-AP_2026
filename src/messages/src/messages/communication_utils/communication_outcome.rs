/// # Communication result
///
/// Describes the result of a communication operation.
///
/// For successful receives, the payload contains the received message.
/// Successful sends carry no payload.
#[derive(Debug)]
pub enum CommsOutcome<T> {
    /// Operation completed successfully.
    ///
    /// The optional payload is `Some(message)` for a receive and `None` for a send.
    Success(Option<T>),
    /// Destination channel is full and the message was not sent.
    Full,
    /// No message was received before the operation's deadline or timeout.
    TimeOut,
    /// The endpoint does not exist, or it was disconnected before the operation.
    NonExistent,
}
