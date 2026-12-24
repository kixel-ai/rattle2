namespace boundary {
class Journal;
class Acked;
class Part;
class Event;
class Address;
class Counter;
class Reader;
class Loan;
class Shared;
class Vault;
class Bag;
class Slip;
class Shelf;
class Noisy;
class Column;
struct Route;
struct Stamp;
class Weight;
struct Sample;
struct Scale;
struct Message;
struct Wide;
class Code;
struct Signal;
enum class Refused : int {
	Short = 3,
	Unknown = 7,
};
struct Only;
enum class Fault : int {
	Unpaid = 2,
	Heavy = 5,
};
struct Kind;
struct NoCode;
} // namespace boundary
namespace snek {
template <>
class ref<::boundary::Journal>;
template <>
class ref_mut<::boundary::Journal>;
template <>
class ref<::boundary::Event>;
template <>
class ref_mut<::boundary::Event>;
template <>
class ref<::boundary::Counter>;
template <>
class ref_mut<::boundary::Counter>;
template <>
class ref<::boundary::Loan>;
template <>
class ref_mut<::boundary::Loan>;
template <>
class ref<::boundary::Shared>;
template <>
class ref_mut<::boundary::Shared>;
template <>
class ref<::boundary::Vault>;
template <>
class ref_mut<::boundary::Vault>;
template <>
class ref<::boundary::Bag>;
template <>
class ref_mut<::boundary::Bag>;
template <>
class ref<::boundary::Shelf>;
template <>
class ref_mut<::boundary::Shelf>;
template <>
class ref<::boundary::Noisy>;
template <>
class ref_mut<::boundary::Noisy>;
} // namespace snek
namespace boundary {
class Journal {
	::std::unique_ptr<::boundary_Journal, ::snek::detail::freeing<&::boundary_Journal_free>> c_raw;
public:
	explicit Journal(::boundary_Journal *raw) noexcept;
	::boundary_Journal *raw() const;
	void drop();
	::snek::ref<::boundary::Journal> as_ref() const;
	::snek::ref_mut<::boundary::Journal> as_mut();
	void append(::boundary::Journal &&other);
	::snek::bytes bytes() const;
	::snek::bytes bytes_mut();
	::std::uint64_t finish() &&;
	static ::boundary::Journal new_();
	void push(::std::uint8_t byte);
	::boundary::Reader reader() const;
	::std::optional<::boundary::Journal> take();
};
class Acked {
	::std::unique_ptr<::boundary_Acked, ::snek::detail::freeing<&::boundary_Acked_free>> c_raw;
public:
	explicit Acked(::boundary_Acked *raw) noexcept;
	::boundary_Acked *raw() const;
	[[nodiscard]] Acked clone() const;
	static ::std::optional<::boundary::Acked> new_(::std::uint64_t packet, ::std::uint16_t size);
	::std::uint64_t packet() const;
	::std::uint16_t size() const;
};
class Part {
	::std::unique_ptr<::boundary_Part, ::snek::detail::freeing<&::boundary_Part_free>> c_raw;
public:
	explicit Part(::boundary_Part *raw) noexcept;
	::boundary_Part *raw() const;
	void drop();
	[[nodiscard]] Part clone() const;
	::std::uint32_t which() const;
	static ::boundary::Part new_bytes(::std::span<const ::std::uint8_t> value);
	::std::optional<::snek::bytes> into_bytes() const;
	static ::boundary::Part new_text(::std::string_view value);
	::std::optional<::snek::text> into_text() const;
	static ::boundary::Part new_acks(::std::span<const ::boundary::Acked> acks);
	::std::optional<::std::vector<::boundary::Acked>> into_acks() const;
};
class Event {
	::std::unique_ptr<::boundary_Event, ::snek::detail::freeing<&::boundary_Event_free>> c_raw;
public:
	explicit Event(::boundary_Event *raw) noexcept;
	::boundary_Event *raw() const;
	void drop();
	::snek::ref<::boundary::Event> as_ref() const;
	::snek::ref_mut<::boundary::Event> as_mut();
	::std::uint32_t which() const;
	static ::boundary::Event new_closed();
	static ::boundary::Event new_data(::snek::input<::std::uint8_t> value);
	::std::optional<::snek::bytes> into_data() &&;
	static ::boundary::Event new_noted(::boundary::Journal &&journal, const ::boundary::Signal &signal);
	::std::optional<::std::tuple<::boundary::Journal, ::boundary::Signal>> into_noted() &&;
};
class Address {
	::std::unique_ptr<::boundary_Address, ::snek::detail::freeing<&::boundary_Address_free>> c_raw;
public:
	explicit Address(::boundary_Address *raw) noexcept;
	::boundary_Address *raw() const;
	void drop();
	[[nodiscard]] Address clone() const;
	bool is_none() const;
	static ::boundary::Address none();
};
class Counter {
	::std::unique_ptr<::boundary_Counter, ::snek::detail::freeing<&::boundary_Counter_free>> c_raw;
public:
	explicit Counter(::boundary_Counter *raw) noexcept;
	::boundary_Counter *raw() const;
	void drop();
	::snek::ref<::boundary::Counter> as_ref() const;
	::snek::ref_mut<::boundary::Counter> as_mut();
	::std::uint32_t add(::std::uint32_t amount) const;
	static ::boundary::Counter new_();
};
class Reader {
	::std::unique_ptr<::boundary_Reader, ::snek::detail::freeing<&::boundary_Reader_free>> c_raw;
public:
	explicit Reader(::boundary_Reader *raw) noexcept;
	::boundary_Reader *raw() const;
	void drop();
	::std::optional<::std::uint8_t> next();
	::snek::bytes rest() const;
};
class Loan {
	::std::unique_ptr<::boundary_Loan, ::snek::detail::freeing<&::boundary_Loan_free>> c_raw;
public:
	explicit Loan(::boundary_Loan *raw) noexcept;
	::boundary_Loan *raw() const;
	void drop();
	::snek::ref<::boundary::Loan> as_ref() const;
	::snek::ref_mut<::boundary::Loan> as_mut();
	static ::boundary::Loan new_(::std::uint64_t amount, ::snek::argument<::std::uint8_t> notes);
	::snek::bytes notes() const;
};
class Shared {
	::std::unique_ptr<::boundary_Shared, ::snek::detail::freeing<&::boundary_Shared_free>> c_raw;
public:
	explicit Shared(::boundary_Shared *raw) noexcept;
	::boundary_Shared *raw() const;
	void drop();
	::snek::ref<::boundary::Shared> as_ref() const;
	::snek::ref_mut<::boundary::Shared> as_mut();
	::std::uint32_t add(::std::uint32_t amount) const;
	::boundary::Shared again() const;
	static ::boundary::Shared new_();
};
class Vault {
	::std::unique_ptr<::boundary_Vault, ::snek::detail::freeing<&::boundary_Vault_free>> c_raw;
public:
	explicit Vault(::boundary_Vault *raw) noexcept;
	::boundary_Vault *raw() const;
	::snek::ref<::boundary::Vault> as_ref() const;
	::snek::ref_mut<::boundary::Vault> as_mut();
	::std::uint64_t deposit(::std::uint64_t amount) const;
	static ::boundary::Vault new_();
};
class Bag {
	::std::unique_ptr<::boundary_Bag, ::snek::detail::freeing<&::boundary_Bag_free>> c_raw;
public:
	explicit Bag(::boundary_Bag *raw) noexcept;
	::boundary_Bag *raw() const;
	void drop();
	::snek::ref<::boundary::Bag> as_ref() const;
	::snek::ref_mut<::boundary::Bag> as_mut();
};
class Slip {
	::std::unique_ptr<::boundary_Slip, ::snek::detail::freeing<&::boundary_Slip_free>> c_raw;
public:
	explicit Slip(::boundary_Slip *raw) noexcept;
	::boundary_Slip *raw() const;
	void drop();
	[[nodiscard]] Slip clone() const;
	[[nodiscard]] ::snek::text debug() const;
	::std::uint32_t which() const;
	static ::boundary::Slip new_blank();
	static ::boundary::Slip new_written(::std::span<const ::std::uint8_t> to, const ::boundary::Stamp &stamp);
	::std::optional<::std::tuple<::snek::bytes, ::boundary::Stamp>> into_written() const;
};
bool operator==(const ::boundary::Slip &a, const ::boundary::Slip &b);
class Shelf {
	::std::unique_ptr<::boundary_Shelf, ::snek::detail::freeing<&::boundary_Shelf_free>> c_raw;
public:
	explicit Shelf(::boundary_Shelf *raw) noexcept;
	::boundary_Shelf *raw() const;
	void drop();
	::snek::ref<::boundary::Shelf> as_ref() const;
	::snek::ref_mut<::boundary::Shelf> as_mut();
	::snek::ref_mut<::boundary::Journal> note(::std::uint8_t byte);
	static ::boundary::Shelf from_parts(::boundary::Journal &&journal, const ::boundary::Column &column);
	::std::tuple<::boundary::Journal, ::boundary::Column> into_parts() &&;
};
class Noisy {
	::std::unique_ptr<::boundary_Noisy, ::snek::detail::freeing<&::boundary_Noisy_free>> c_raw;
public:
	explicit Noisy(::boundary_Noisy *raw) noexcept;
	::boundary_Noisy *raw() const;
	::snek::ref<::boundary::Noisy> as_ref() const;
	::snek::ref_mut<::boundary::Noisy> as_mut();
	::std::uint64_t amount() const;
	static ::boundary::Noisy new_(::std::uint64_t amount);
};
class Column {
	::boundary_Column c_raw;
public:
	explicit Column(const ::boundary_Column &raw) noexcept;
	const ::boundary_Column &raw() const noexcept;
	[[nodiscard]] static ::std::expected<::boundary::Column, ::std::monostate> try_from_u32(::std::uint32_t value);
	::std::uint32_t into_u32() const;
};
struct Sample {
	bool is_last;
	::std::uint64_t at;
	::std::int16_t level;
	[[nodiscard]] ::snek::text debug() const;
	::boundary::Sample moved(::std::uint64_t by) const;
	static ::boundary::Sample new_(::std::uint64_t at, ::std::int16_t level);
	void raise(::std::int16_t by);
};
bool operator==(const ::boundary::Sample &a, const ::boundary::Sample &b);
struct Route {
	::std::tuple<::std::uint16_t, bool> port;
	::std::optional<::std::vector<::std::tuple<::std::uint16_t, bool>>> others;
	::boundary::Sample sample;
	[[nodiscard]] ::snek::text debug() const;
};
bool operator==(const ::boundary::Route &a, const ::boundary::Route &b);
struct Stamp {
	bool is_paid;
	::std::uint32_t day;
	[[nodiscard]] ::snek::text debug() const;
};
bool operator==(const ::boundary::Stamp &a, const ::boundary::Stamp &b);
class Weight {
	::boundary_Weight c_raw;
public:
	explicit Weight(const ::boundary_Weight &raw) noexcept;
	const ::boundary_Weight &raw() const noexcept;
};
struct Scale {
	::std::uint8_t _0;
	float _1;
	::std::array<::std::uint16_t, 3> _2;
	[[nodiscard]] ::snek::text debug() const;
};
bool operator==(const ::boundary::Scale &a, const ::boundary::Scale &b);
struct Kind_Plain {};
struct Kind_Tagged {
	::snek::text _0;
};
struct Kind_Levels {
	::std::vector<::std::uint32_t> levels;
	::std::tuple<::std::uint8_t, bool> pair;
};
struct Kind : ::std::variant<Kind_Plain, Kind_Tagged, Kind_Levels> {
	using variant::variant;
	[[nodiscard]] ::snek::text debug() const;
};
bool operator==(const ::boundary::Kind &a, const ::boundary::Kind &b);
struct Message {
	::snek::text name;
	::std::array<::std::uint8_t, 4> key;
	::snek::bytes body;
	::std::vector<::boundary::Sample> samples;
	::boundary::Kind kind;
	::std::optional<::std::tuple<::std::uint16_t, ::boundary::Column>> route;
	::std::tuple<::snek::text, ::snek::bytes, ::boundary::Kind> into_parts() const;
	static ::boundary::Message new_(::snek::argument<char> name, const ::std::array<::std::uint8_t, 4> &key);
	::std::uint64_t number() const;
	void push(::std::uint8_t byte);
};
struct Wide {
	::std::uint8_t small;
	::snek::u128 number;
	[[nodiscard]] ::snek::text debug() const;
	void grow();
	::std::uint64_t low() const;
};
bool operator==(const ::boundary::Wide &a, const ::boundary::Wide &b);
class Code {
	::boundary_Code c_raw;
public:
	explicit Code(const ::boundary_Code &raw) noexcept;
	const ::boundary_Code &raw() const noexcept;
	::std::uint8_t gap() const;
	[[nodiscard]] static ::std::expected<::boundary::Code, ::boundary::NoCode> try_from_array_u8_2(const ::std::array<::std::uint8_t, 2> &value);
	[[nodiscard]] static ::std::expected<::boundary::Code, ::boundary::NoCode> try_from_bytes(::snek::argument<::std::uint8_t> value);
	::std::tuple<::std::uint8_t, ::std::uint8_t> into_tuple_u8_u8() const;
};
struct Signal_Idle {};
struct Signal_Level {
	::std::uint32_t _0;
};
struct Signal_Span {
	::std::uint64_t start;
	::std::uint16_t len;
};
struct Signal_At {
	::boundary::Column _0;
};
struct Signal_Near {
	::std::optional<::boundary::Column> _0;
	bool _1;
};
struct Signal_Wide {
	::snek::u128 _0;
};
struct Signal : ::std::variant<Signal_Idle, Signal_Level, Signal_Span, Signal_At, Signal_Near, Signal_Wide> {
	using variant::variant;
	::std::size_t size() const;
};
struct Only_Pair {
	::std::uint8_t _0;
	::std::uint32_t _1;
};
struct Only : ::std::variant<Only_Pair> {
	using variant::variant;
	[[nodiscard]] ::snek::text debug() const;
};
bool operator==(const ::boundary::Only &a, const ::boundary::Only &b);
struct NoCode_Length {
	::std::size_t _0;
};
struct NoCode_Order {
	::std::uint8_t low;
	::std::uint8_t high;
};
struct NoCode : ::std::variant<NoCode_Length, NoCode_Order> {
	using variant::variant;
	[[nodiscard]] ::snek::text debug() const;
};
bool operator==(const ::boundary::NoCode &a, const ::boundary::NoCode &b);
[[nodiscard]] ::snek::bytes buf_copy(::std::span<const ::std::uint8_t> from);
[[nodiscard]] ::snek::text buf_copy(::std::string_view from);
[[nodiscard]] ::snek::ref<::snek::bytes> buf_as_ref(const ::snek::bytes &from);
[[nodiscard]] ::snek::ref<::snek::text> str_as_ref(const ::snek::text &from);
[[nodiscard]] ::snek::bytes ref_bytes(::snek::ref<::snek::bytes> from);
[[nodiscard]] ::snek::text ref_bytes(::snek::ref<::snek::text> from);
[[nodiscard]] ::snek::text Refused_debug(::boundary::Refused self);
[[nodiscard]] ::snek::text Fault_debug(::boundary::Fault self);
::std::uint8_t mask(const ::boundary::Column &column);
::std::uint64_t remaining(::std::uint64_t now, ::std::uint64_t start, ::std::uint64_t timeout);
::std::size_t count_if(::snek::argument<::std::uint8_t> bytes, ::snek::callback<bool(::std::uint8_t)> test);
::std::uint64_t deposit(::std::uint64_t amount);
::std::optional<::std::uint32_t> first_digit(::snek::argument<char> text);
void reverse(::snek::bytes &bytes);
::std::uint64_t operators(::snek::argument<::std::uint8_t> bytes);
::std::uint64_t vectors(::snek::argument<::std::uint8_t> bytes);
::std::uint64_t zoo(::snek::argument<::std::uint8_t> bytes);
::std::uint64_t levels(::snek::argument<::std::uint8_t> bytes);
::std::uint32_t halvings(::std::uint64_t number);
::std::size_t logged(::snek::ref_mut<::boundary::Journal> log, ::snek::argument<::std::uint8_t> line, ::std::span<const ::std::tuple<::std::uint16_t, bool>> ports);
::snek::bytes longest(::std::span<const ::std::uint8_t> first, ::std::span<const ::std::uint8_t> second);
::snek::ref<::snek::bytes> longest(::snek::ref<::snek::bytes> first, ::snek::ref<::snek::bytes> second);
[[nodiscard]] ::std::expected<::boundary::Route, ::std::tuple<::std::uint16_t, bool>> opened(const ::boundary::Route &route, ::std::uint16_t least);
::std::uint64_t count_cases(::snek::argument<::std::uint8_t> bytes);
::std::uint64_t deposit_cases(::snek::argument<::std::uint8_t> bytes);
::std::uint64_t digit_cases(::snek::argument<::std::uint8_t> bytes);
::std::uint64_t mask_cases(::snek::argument<::std::uint8_t> bytes);
::std::uint64_t remaining_cases(::snek::argument<::std::uint8_t> bytes);
::std::uint64_t reverse_cases(::snek::argument<::std::uint8_t> bytes);
::std::vector<::boundary::Acked> after(::std::span<const ::boundary::Acked> acks, ::std::size_t count);
::std::vector<::boundary::Acked> after_mut(::std::vector<::boundary::Acked> &acks, ::std::size_t count);
::std::uint64_t crossing_cases(::snek::argument<::std::uint8_t> bytes);
::std::optional<::snek::bytes> cut(::snek::bytes &bytes, ::std::size_t at);
[[nodiscard]] ::std::expected<::boundary::Signal, ::boundary::Refused> decode(::snek::argument<::std::uint8_t> bytes);
void encode(const ::boundary::Signal &signal, ::snek::bytes &out_);
::snek::bytes extended(::snek::input<::std::uint8_t> first, ::snek::argument<::std::uint8_t> second);
void halve(::std::vector<::boundary::Acked> &acks);
::boundary::Part part(::std::span<const ::std::uint8_t> bytes, ::std::span<const ::boundary::Acked> acks);
::boundary::Only swapped(const ::boundary::Only &it);
::boundary::Event turned(::boundary::Event &&event);
::std::uint64_t unused(::std::span<const ::boundary::Acked> acks);
::std::uint64_t weight(::boundary::Event &&event);
::std::uint64_t hash(::snek::argument<::std::uint8_t> bytes);
::boundary::Journal joined(::std::optional<::boundary::Journal> &&first, const ::boundary::Journal *second);
::snek::ref<::boundary::Journal> longer(::snek::ref<::boundary::Journal> left, ::snek::ref<::boundary::Journal> right);
::std::uint64_t owned_cases(::snek::argument<::std::uint8_t> bytes);
::std::uint64_t returned();
::boundary::Bag bag();
::std::optional<::snek::bytes> last(const ::boundary::Bag &bag);
::std::optional<::snek::ref<::snek::bytes>> last(::snek::ref<::boundary::Bag> bag);
[[nodiscard]] ::std::expected<::std::uint32_t, ::boundary::Fault> latest(::std::span<const ::boundary::Stamp> stamps);
::boundary::Stamp paid(const ::boundary::Stamp &stamp, ::std::uint32_t days);
::std::uint64_t parcels_cases(::snek::argument<::std::uint8_t> bytes);
::std::uint16_t price(const ::boundary::Weight &weight);
::std::size_t put(::snek::ref_mut<::boundary::Bag> bag, ::snek::argument<::std::uint8_t> thing);
::boundary::Slip slip(::std::span<const ::std::uint8_t> bytes);
::std::uint64_t slip_number(const ::boundary::Slip &slip);
[[nodiscard]] ::std::expected<::boundary::Weight, ::boundary::Fault> weighed(::std::uint16_t grams);
void add_sample(::std::vector<::boundary::Sample> &samples, const ::boundary::Sample &sample);
::std::vector<::boundary::Sample> chosen(::std::span<const ::boundary::Sample> samples, ::snek::callback<::std::optional<::boundary::Sample>(::boundary::Sample, ::std::tuple<::std::uint8_t, ::std::array<::std::uint8_t, 2>>)> choose);
::std::tuple<::std::uint32_t, ::snek::bytes, ::std::expected<::std::size_t, ::std::size_t>> coded(::snek::argument<::std::uint8_t> bytes, const ::std::array<::std::uint8_t, 4> &key, ::std::size_t room);
::std::optional<::boundary::Sample> last_mut(::std::vector<::boundary::Sample> &samples);
::std::optional<::boundary::Shelf> last_shelf(::std::vector<::boundary::Shelf> &&shelves);
::snek::bytes piped(::snek::argument<::std::uint8_t> bytes, ::snek::callback<::snek::bytes(::snek::bytes)> pipe);
void repeat(::snek::text &text);
::std::uint64_t samples_number(::std::span<const ::boundary::Sample> samples);
::boundary::Scale scaled(const ::boundary::Scale &it);
::boundary::Message sent(const ::boundary::Message &message, ::snek::callback<::std::expected<::boundary::Message, ::snek::text>(::boundary::Message, ::boundary::Column)> send);
::snek::text sentence(::std::span<const ::snek::text> words);
::std::vector<::boundary::Shelf> shelves(::snek::argument<::std::uint8_t> bytes);
void turn(::boundary::Kind &kind);
::std::uint64_t values_cases(::snek::argument<::std::uint8_t> bytes);
::std::optional<::boundary::Wide> widest(::std::span<const ::boundary::Wide> all);
::std::vector<::snek::text> words(::snek::argument<char> text);
} // namespace boundary
namespace snek {
template <>
class ref<::boundary::Journal> {
	::boundary_Journal_ref c_raw;
public:
	explicit ref(::boundary_Journal_ref raw) noexcept;
	ref(const ::boundary::Journal &from);
	ref(const ::boundary::Journal &&from) = delete;
	::boundary_Journal_ref raw() const noexcept;
	::snek::ref<::snek::bytes> bytes() const;
};
template <>
class ref_mut<::boundary::Journal> : public ref<::boundary::Journal> {
public:
	explicit ref_mut(::boundary_Journal_mut raw) noexcept;
	ref_mut(::boundary::Journal &from);
	ref_mut(::boundary::Journal &&from) = delete;
	::boundary_Journal_mut raw() const noexcept;
	void append(::boundary::Journal &&other) const;
	::snek::ref_mut<::snek::bytes> bytes_mut() const;
	void push(::std::uint8_t byte) const;
	::std::optional<::boundary::Journal> take() const;
};
template <>
class ref<::boundary::Event> {
	::boundary_Event_ref c_raw;
public:
	explicit ref(::boundary_Event_ref raw) noexcept;
	ref(const ::boundary::Event &from);
	ref(const ::boundary::Event &&from) = delete;
	::boundary_Event_ref raw() const noexcept;
	::std::uint32_t which() const;
};
template <>
class ref_mut<::boundary::Event> : public ref<::boundary::Event> {
public:
	explicit ref_mut(::boundary_Event_mut raw) noexcept;
	ref_mut(::boundary::Event &from);
	ref_mut(::boundary::Event &&from) = delete;
	::boundary_Event_mut raw() const noexcept;
};
template <>
class ref<::boundary::Counter> {
	::boundary_Counter_ref c_raw;
public:
	explicit ref(::boundary_Counter_ref raw) noexcept;
	ref(const ::boundary::Counter &from);
	ref(const ::boundary::Counter &&from) = delete;
	::boundary_Counter_ref raw() const noexcept;
	::std::uint32_t add(::std::uint32_t amount) const;
};
template <>
class ref_mut<::boundary::Counter> : public ref<::boundary::Counter> {
public:
	explicit ref_mut(::boundary_Counter_mut raw) noexcept;
	ref_mut(::boundary::Counter &from);
	ref_mut(::boundary::Counter &&from) = delete;
	::boundary_Counter_mut raw() const noexcept;
};
template <>
class ref<::boundary::Loan> {
	::boundary_Loan_ref c_raw;
public:
	explicit ref(::boundary_Loan_ref raw) noexcept;
	ref(const ::boundary::Loan &from);
	ref(const ::boundary::Loan &&from) = delete;
	::boundary_Loan_ref raw() const noexcept;
	::snek::ref<::snek::bytes> notes() const;
};
template <>
class ref_mut<::boundary::Loan> : public ref<::boundary::Loan> {
public:
	explicit ref_mut(::boundary_Loan_mut raw) noexcept;
	ref_mut(::boundary::Loan &from);
	ref_mut(::boundary::Loan &&from) = delete;
	::boundary_Loan_mut raw() const noexcept;
};
template <>
class ref<::boundary::Shared> {
	::boundary_Shared_ref c_raw;
public:
	explicit ref(::boundary_Shared_ref raw) noexcept;
	ref(const ::boundary::Shared &from);
	ref(const ::boundary::Shared &&from) = delete;
	::boundary_Shared_ref raw() const noexcept;
	::std::uint32_t add(::std::uint32_t amount) const;
	::boundary::Shared again() const;
};
template <>
class ref_mut<::boundary::Shared> : public ref<::boundary::Shared> {
public:
	explicit ref_mut(::boundary_Shared_mut raw) noexcept;
	ref_mut(::boundary::Shared &from);
	ref_mut(::boundary::Shared &&from) = delete;
	::boundary_Shared_mut raw() const noexcept;
};
template <>
class ref<::boundary::Vault> {
	::boundary_Vault_ref c_raw;
public:
	explicit ref(::boundary_Vault_ref raw) noexcept;
	ref(const ::boundary::Vault &from);
	ref(const ::boundary::Vault &&from) = delete;
	::boundary_Vault_ref raw() const noexcept;
	::std::uint64_t deposit(::std::uint64_t amount) const;
};
template <>
class ref_mut<::boundary::Vault> : public ref<::boundary::Vault> {
public:
	explicit ref_mut(::boundary_Vault_mut raw) noexcept;
	ref_mut(::boundary::Vault &from);
	ref_mut(::boundary::Vault &&from) = delete;
	::boundary_Vault_mut raw() const noexcept;
};
template <>
class ref<::boundary::Bag> {
	::boundary_Bag_ref c_raw;
public:
	explicit ref(::boundary_Bag_ref raw) noexcept;
	ref(const ::boundary::Bag &from);
	ref(const ::boundary::Bag &&from) = delete;
	::boundary_Bag_ref raw() const noexcept;
};
template <>
class ref_mut<::boundary::Bag> : public ref<::boundary::Bag> {
public:
	explicit ref_mut(::boundary_Bag_mut raw) noexcept;
	ref_mut(::boundary::Bag &from);
	ref_mut(::boundary::Bag &&from) = delete;
	::boundary_Bag_mut raw() const noexcept;
};
template <>
class ref<::boundary::Shelf> {
	::boundary_Shelf_ref c_raw;
public:
	explicit ref(::boundary_Shelf_ref raw) noexcept;
	ref(const ::boundary::Shelf &from);
	ref(const ::boundary::Shelf &&from) = delete;
	::boundary_Shelf_ref raw() const noexcept;
};
template <>
class ref_mut<::boundary::Shelf> : public ref<::boundary::Shelf> {
public:
	explicit ref_mut(::boundary_Shelf_mut raw) noexcept;
	ref_mut(::boundary::Shelf &from);
	ref_mut(::boundary::Shelf &&from) = delete;
	::boundary_Shelf_mut raw() const noexcept;
	::snek::ref_mut<::boundary::Journal> note(::std::uint8_t byte) const;
};
template <>
class ref<::boundary::Noisy> {
	::boundary_Noisy_ref c_raw;
public:
	explicit ref(::boundary_Noisy_ref raw) noexcept;
	ref(const ::boundary::Noisy &from);
	ref(const ::boundary::Noisy &&from) = delete;
	::boundary_Noisy_ref raw() const noexcept;
	::std::uint64_t amount() const;
};
template <>
class ref_mut<::boundary::Noisy> : public ref<::boundary::Noisy> {
public:
	explicit ref_mut(::boundary_Noisy_mut raw) noexcept;
	ref_mut(::boundary::Noisy &from);
	ref_mut(::boundary::Noisy &&from) = delete;
	::boundary_Noisy_mut raw() const noexcept;
};
} // namespace snek
