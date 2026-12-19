#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    unused_extern_crates,
    clippy::type_complexity
)]
#[rustfmt::skip]
extern crate alloc;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Sender(pub loom::ThreadName);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Receiver(pub loom::ThreadName);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RequestId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for RequestId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Result_Data {
    pub request_id: RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Request {
    Order(alloc::string::String),
    Question(alloc::string::String),
    Verbatim(alloc::string::String),
    Paraphrased(alloc::string::String),
    Notice(alloc::string::String),
    Result(Result_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Letter {
    pub sender: Sender,
    pub request_id: RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Message {
    Order(Letter),
    Question(Letter),
    Verbatim(Letter),
    Paraphrased(Letter),
    Notice(Letter),
    Result(Letter),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Send_Data {
    pub sender: Sender,
    pub receiver: Receiver,
    pub request: Request,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    Send(Send_Data),
    List,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Output {
    Sent(RequestId),
    Listed(alloc::vec::Vec<loom::ThreadName>),
    Down(Receiver),
    Refused(i64),
    Unobserved(nexus::Unobserved),
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn send(&self, send: &Send_Data) -> core::result::Result<RequestId, Output>;
    fn list(&self) -> core::result::Result<alloc::vec::Vec<loom::ThreadName>, Output>;
}
#[rustfmt::skip]
pub trait Answerable {
    type Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Self::Answer;
}
#[rustfmt::skip]
impl Answerable for Input {
    type Answer = Output;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Output {
        match self {
            Input::Send(carried) => {
                nexus.send(carried).map_or_else(|refusal| refusal, Output::Sent)
            }
            Input::List => nexus.list().map_or_else(|refusal| refusal, Output::Listed),
        }
    }
}
#[rustfmt::skip]
impl ::signal::Contracted for Sender {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(7232025749819050046i64),
        &[<::loom::ThreadName as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Receiver {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-546764706160298338i64),
        &[<::loom::ThreadName as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for RequestId {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-6367752413827476093i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Request {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(8475779189668409887i64),
        &[<RequestId as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Letter {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-8652456088059474912i64),
        &[
            <Sender as ::signal::Contracted>::CONTRACT_DIGEST,
            <RequestId as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Message {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(1243038706036069447i64),
        &[
            <Letter as ::signal::Contracted>::CONTRACT_DIGEST,
            <Letter as ::signal::Contracted>::CONTRACT_DIGEST,
            <Letter as ::signal::Contracted>::CONTRACT_DIGEST,
            <Letter as ::signal::Contracted>::CONTRACT_DIGEST,
            <Letter as ::signal::Contracted>::CONTRACT_DIGEST,
            <Letter as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Input {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-3464862474228549143i64),
        &[
            <Sender as ::signal::Contracted>::CONTRACT_DIGEST,
            <Receiver as ::signal::Contracted>::CONTRACT_DIGEST,
            <Request as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Greeting for Input {
    const GREETING: ::signal::ContractDigest = ::signal::Handshake::composed(
        <Input as ::signal::Contracted>::CONTRACT_DIGEST,
        &[<Output as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Output {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(3262193978729562088i64),
        &[
            <RequestId as ::signal::Contracted>::CONTRACT_DIGEST,
            <::loom::ThreadName as ::signal::Contracted>::CONTRACT_DIGEST,
            <Receiver as ::signal::Contracted>::CONTRACT_DIGEST,
            <::nexus::Unobserved as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
