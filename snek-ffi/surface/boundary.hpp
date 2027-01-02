extern "C" ::snek_status boundary_String_callback_check(const boundary_String *);
extern "C" ::snek_status boundary_Bytes_callback_check(const boundary_Bytes *);
extern "C" ::snek_status boundary_Message_callback_check(const boundary_Message *);
namespace boundary {
class Journal;
struct Journal_ref;
class Route;
struct Route_ref;
class Event;
struct Event_ref;
class Counter;
struct Counter_ref;
class Reader;
struct Reader_ref;
class Vault;
struct Vault_ref;
class Bag;
struct Bag_ref;
class Slip;
struct Slip_ref;
class Drawer;
struct Drawer_ref;
class Shelf;
struct Shelf_ref;
class Message;
struct Message_ref;
class Kind;
struct Kind_ref;
class Noisy;
struct Noisy_ref;
class Vec_tuple_u16_bool;
struct Vec_tuple_u16_bool_ref;
class Bytes;
struct Bytes_ref;
struct Bytes_mut;
class String;
struct String_ref;
class Vec_u32;
struct Vec_u32_ref;
class Vec_Sample;
struct Vec_Sample_ref;
class Vec_Acked;
struct Vec_Acked_ref;
class Vec_Stamp;
struct Vec_Stamp_ref;
class Vec_Shelf;
struct Vec_Shelf_ref;
class Vec_String;
struct Vec_String_ref;
class Vec_Wide;
struct Vec_Wide_ref;
struct Journal_ref : ::boundary_Journal_ref {
	explicit Journal_ref(const ::boundary_Journal_ref &raw) noexcept : ::boundary_Journal_ref(raw) {}
	::boundary::Bytes_ref bytes() const;
};
class Journal : public ::snek::handle<Journal, ::boundary_Journal, ::boundary_Journal_free> {
	friend struct ::snek::detail::factory;
	explicit Journal(::boundary_Journal *c_raw) noexcept : ::snek::handle<Journal, ::boundary_Journal, ::boundary_Journal_free>(c_raw) {}
public:
	Journal_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Journal_ref c_ok{};
		auto c_status = ::boundary_Journal_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Journal::as_ref", ::boundary_status_message);
		return Journal_ref(c_ok);
	}
	Journal_ref as_ref() const && = delete;
	void append(::boundary::Journal &&other);
	::boundary::Bytes_mut bytes_mut();
	uint64_t finish() &&;
	[[nodiscard]] static ::boundary::Journal new_();
	void push(uint8_t byte);
	[[nodiscard]] ::boundary::Reader reader() const;
	[[nodiscard]] ::std::optional<::boundary::Journal> take();
};
struct Route_ref : ::boundary_Route_ref {
	explicit Route_ref(const ::boundary_Route_ref &raw) noexcept : ::boundary_Route_ref(raw) {}
	[[nodiscard]] ::boundary::String debug() const;
	::boundary_tuple_u16_bool get_port() const;
	::std::optional<::boundary::Vec_tuple_u16_bool_ref> get_others() const;
	::boundary_Sample get_sample() const;
	[[nodiscard]] ::boundary::Route clone() const;
};
class Route : public ::snek::handle<Route, ::boundary_Route, ::boundary_Route_free> {
	friend struct ::snek::detail::factory;
	explicit Route(::boundary_Route *c_raw) noexcept : ::snek::handle<Route, ::boundary_Route, ::boundary_Route_free>(c_raw) {}
public:
	Route_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Route_ref c_ok{};
		auto c_status = ::boundary_Route_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Route::as_ref", ::boundary_status_message);
		return Route_ref(c_ok);
	}
	Route_ref as_ref() const && = delete;
	[[nodiscard]] static ::boundary::Route from_fields(::boundary_tuple_u16_bool port, ::std::optional<::boundary::Vec_tuple_u16_bool> &&others, ::boundary_Sample sample);
	[[nodiscard]] ::std::tuple<::boundary_tuple_u16_bool, ::std::optional<::boundary::Vec_tuple_u16_bool>, ::boundary_Sample> into_fields() &&;
};
struct Event_ref : ::boundary_Event_ref {
	explicit Event_ref(const ::boundary_Event_ref &raw) noexcept : ::boundary_Event_ref(raw) {}
	::boundary_Event_Kind which() const;
	::std::optional<::boundary::Bytes_ref> get_data() const;
	::std::optional<::boundary::Journal_ref> get_noted_journal() const;
	::boundary_option_Signal get_noted_signal() const;
};
class Event : public ::snek::handle<Event, ::boundary_Event, ::boundary_Event_free> {
	friend struct ::snek::detail::factory;
	explicit Event(::boundary_Event *c_raw) noexcept : ::snek::handle<Event, ::boundary_Event, ::boundary_Event_free>(c_raw) {}
public:
	Event_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Event_ref c_ok{};
		auto c_status = ::boundary_Event_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Event::as_ref", ::boundary_status_message);
		return Event_ref(c_ok);
	}
	Event_ref as_ref() const && = delete;
	[[nodiscard]] static ::boundary::Event new_closed();
	[[nodiscard]] static ::boundary::Event new_data(::boundary::Bytes &&value);
	[[nodiscard]] ::std::optional<::boundary::Bytes> into_data() &&;
	[[nodiscard]] static ::boundary::Event new_noted(::boundary::Journal &&journal, ::boundary_Signal signal);
	[[nodiscard]] ::std::optional<::std::tuple<::boundary::Journal, ::boundary_Signal>> into_noted() &&;
};
struct Counter_ref : ::boundary_Counter_ref {
	explicit Counter_ref(const ::boundary_Counter_ref &raw) noexcept : ::boundary_Counter_ref(raw) {}
	uint32_t add(uint32_t amount) const;
};
class Counter : public ::snek::handle<Counter, ::boundary_Counter, ::boundary_Counter_free> {
	friend struct ::snek::detail::factory;
	explicit Counter(::boundary_Counter *c_raw) noexcept : ::snek::handle<Counter, ::boundary_Counter, ::boundary_Counter_free>(c_raw) {}
public:
	Counter_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Counter_ref c_ok{};
		auto c_status = ::boundary_Counter_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Counter::as_ref", ::boundary_status_message);
		return Counter_ref(c_ok);
	}
	Counter_ref as_ref() const && = delete;
	[[nodiscard]] static ::boundary::Counter new_();
};
struct Reader_ref : ::boundary_Reader_ref {
	explicit Reader_ref(const ::boundary_Reader_ref &raw) noexcept : ::boundary_Reader_ref(raw) {}
	::boundary::Bytes_ref rest() const;
};
class Reader : public ::snek::handle<Reader, ::boundary_Reader, ::boundary_Reader_free> {
	friend struct ::snek::detail::factory;
	explicit Reader(::boundary_Reader *c_raw) noexcept : ::snek::handle<Reader, ::boundary_Reader, ::boundary_Reader_free>(c_raw) {}
public:
	Reader_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Reader_ref c_ok{};
		auto c_status = ::boundary_Reader_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Reader::as_ref", ::boundary_status_message);
		return Reader_ref(c_ok);
	}
	Reader_ref as_ref() const && = delete;
	::boundary_option_u8 next();
};
struct Vault_ref : ::boundary_Vault_ref {
	explicit Vault_ref(const ::boundary_Vault_ref &raw) noexcept : ::boundary_Vault_ref(raw) {}
	uint64_t deposit(uint64_t amount) const;
};
class Vault : public ::snek::handle<Vault, ::boundary_Vault, ::boundary_Vault_free> {
	friend struct ::snek::detail::factory;
	explicit Vault(::boundary_Vault *c_raw) noexcept : ::snek::handle<Vault, ::boundary_Vault, ::boundary_Vault_free>(c_raw) {}
public:
	Vault_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Vault_ref c_ok{};
		auto c_status = ::boundary_Vault_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Vault::as_ref", ::boundary_status_message);
		return Vault_ref(c_ok);
	}
	Vault_ref as_ref() const && = delete;
	[[nodiscard]] static ::boundary::Vault new_();
};
struct Bag_ref : ::boundary_Bag_ref {
	explicit Bag_ref(const ::boundary_Bag_ref &raw) noexcept : ::boundary_Bag_ref(raw) {}
};
class Bag : public ::snek::handle<Bag, ::boundary_Bag, ::boundary_Bag_free> {
	friend struct ::snek::detail::factory;
	explicit Bag(::boundary_Bag *c_raw) noexcept : ::snek::handle<Bag, ::boundary_Bag, ::boundary_Bag_free>(c_raw) {}
public:
	Bag_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Bag_ref c_ok{};
		auto c_status = ::boundary_Bag_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Bag::as_ref", ::boundary_status_message);
		return Bag_ref(c_ok);
	}
	Bag_ref as_ref() const && = delete;
};
struct Slip_ref : ::boundary_Slip_ref {
	explicit Slip_ref(const ::boundary_Slip_ref &raw) noexcept : ::boundary_Slip_ref(raw) {}
	[[nodiscard]] ::boundary::String debug() const;
	::boundary_Slip_Kind which() const;
	::std::optional<::boundary::Bytes_ref> get_written_to() const;
	::boundary_option_Stamp get_written_stamp() const;
	[[nodiscard]] ::boundary::Slip clone() const;
};
class Slip : public ::snek::handle<Slip, ::boundary_Slip, ::boundary_Slip_free> {
	friend struct ::snek::detail::factory;
	explicit Slip(::boundary_Slip *c_raw) noexcept : ::snek::handle<Slip, ::boundary_Slip, ::boundary_Slip_free>(c_raw) {}
public:
	Slip_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Slip_ref c_ok{};
		auto c_status = ::boundary_Slip_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Slip::as_ref", ::boundary_status_message);
		return Slip_ref(c_ok);
	}
	Slip_ref as_ref() const && = delete;
	[[nodiscard]] static ::boundary::Slip new_blank();
	[[nodiscard]] static ::boundary::Slip new_written(const ::boundary::Bytes &to, ::boundary_Stamp stamp);
};
struct Drawer_ref : ::boundary_Drawer_ref {
	explicit Drawer_ref(const ::boundary_Drawer_ref &raw) noexcept : ::boundary_Drawer_ref(raw) {}
	::std::optional<::boundary::String_ref> get_label() const;
	::boundary::Vec_u32_ref get_pages() const;
	::boundary_option_Sash get_sash() const;
};
class Drawer : public ::snek::handle<Drawer, ::boundary_Drawer, ::boundary_Drawer_free> {
	friend struct ::snek::detail::factory;
	explicit Drawer(::boundary_Drawer *c_raw) noexcept : ::snek::handle<Drawer, ::boundary_Drawer, ::boundary_Drawer_free>(c_raw) {}
public:
	Drawer_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Drawer_ref c_ok{};
		auto c_status = ::boundary_Drawer_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Drawer::as_ref", ::boundary_status_message);
		return Drawer_ref(c_ok);
	}
	Drawer_ref as_ref() const && = delete;
	[[nodiscard]] static ::boundary::Drawer from_fields(::std::optional<::boundary::String> &&label, ::boundary::Vec_u32 &&pages, ::boundary_option_Sash sash);
	[[nodiscard]] ::std::tuple<::std::optional<::boundary::String>, ::boundary::Vec_u32, ::boundary_option_Sash> into_fields() &&;
};
struct Shelf_ref : ::boundary_Shelf_ref {
	explicit Shelf_ref(const ::boundary_Shelf_ref &raw) noexcept : ::boundary_Shelf_ref(raw) {}
	::boundary::Journal_ref get_journal() const;
	::boundary_Column get_column() const;
};
class Shelf : public ::snek::handle<Shelf, ::boundary_Shelf, ::boundary_Shelf_free> {
	friend struct ::snek::detail::factory;
	explicit Shelf(::boundary_Shelf *c_raw) noexcept : ::snek::handle<Shelf, ::boundary_Shelf, ::boundary_Shelf_free>(c_raw) {}
public:
	Shelf_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Shelf_ref c_ok{};
		auto c_status = ::boundary_Shelf_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Shelf::as_ref", ::boundary_status_message);
		return Shelf_ref(c_ok);
	}
	Shelf_ref as_ref() const && = delete;
	[[nodiscard]] static ::boundary::Shelf from_fields(::boundary::Journal &&journal, ::boundary_Column column);
	[[nodiscard]] ::std::tuple<::boundary::Journal, ::boundary_Column> into_fields() &&;
};
struct Message_ref : ::boundary_Message_ref {
	explicit Message_ref(const ::boundary_Message_ref &raw) noexcept : ::boundary_Message_ref(raw) {}
	uint64_t number() const;
	::boundary::String_ref get_name() const;
	::boundary_array_u8_4 get_key() const;
	::boundary::Bytes_ref get_body() const;
	::boundary::Vec_Sample_ref get_samples() const;
	::boundary::Kind_ref get_kind() const;
	::boundary_option_tuple_u16_Column get_route() const;
	[[nodiscard]] ::boundary::Message clone() const;
};
class Message : public ::snek::handle<Message, ::boundary_Message, ::boundary_Message_free> {
	friend struct ::snek::detail::factory;
	explicit Message(::boundary_Message *c_raw) noexcept : ::snek::handle<Message, ::boundary_Message, ::boundary_Message_free>(c_raw) {}
public:
	Message_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Message_ref c_ok{};
		auto c_status = ::boundary_Message_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Message::as_ref", ::boundary_status_message);
		return Message_ref(c_ok);
	}
	Message_ref as_ref() const && = delete;
	[[nodiscard]] ::std::tuple<::boundary::String, ::boundary::Bytes, ::boundary::Kind> into_parts() &&;
	[[nodiscard]] static ::boundary::Message new_(::boundary::String_ref name, ::boundary_array_u8_4 key);
	void push(uint8_t byte);
	[[nodiscard]] static ::boundary::Message from_fields(::boundary::String &&name, ::boundary_array_u8_4 key, ::boundary::Bytes &&body, ::boundary::Vec_Sample &&samples, ::boundary::Kind &&kind, ::boundary_option_tuple_u16_Column route);
	[[nodiscard]] ::std::tuple<::boundary::String, ::boundary_array_u8_4, ::boundary::Bytes, ::boundary::Vec_Sample, ::boundary::Kind, ::boundary_option_tuple_u16_Column> into_fields() &&;
};
struct Kind_ref : ::boundary_Kind_ref {
	explicit Kind_ref(const ::boundary_Kind_ref &raw) noexcept : ::boundary_Kind_ref(raw) {}
	[[nodiscard]] ::boundary::String debug() const;
	::boundary_Kind_Kind which() const;
	::std::optional<::boundary::String_ref> get_tagged() const;
	::std::optional<::boundary::Vec_u32_ref> get_levels_levels() const;
	::boundary_option_tuple_u8_bool get_levels_pair() const;
	[[nodiscard]] ::boundary::Kind clone() const;
};
class Kind : public ::snek::handle<Kind, ::boundary_Kind, ::boundary_Kind_free> {
	friend struct ::snek::detail::factory;
	explicit Kind(::boundary_Kind *c_raw) noexcept : ::snek::handle<Kind, ::boundary_Kind, ::boundary_Kind_free>(c_raw) {}
public:
	Kind_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Kind_ref c_ok{};
		auto c_status = ::boundary_Kind_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Kind::as_ref", ::boundary_status_message);
		return Kind_ref(c_ok);
	}
	Kind_ref as_ref() const && = delete;
	[[nodiscard]] static ::boundary::Kind new_plain();
	[[nodiscard]] static ::boundary::Kind new_tagged(::boundary::String &&value);
	[[nodiscard]] ::std::optional<::boundary::String> into_tagged() &&;
	[[nodiscard]] static ::boundary::Kind new_levels(::boundary::Vec_u32 &&levels, ::boundary_tuple_u8_bool pair);
	[[nodiscard]] ::std::optional<::std::tuple<::boundary::Vec_u32, ::boundary_tuple_u8_bool>> into_levels() &&;
};
struct Noisy_ref : ::boundary_Noisy_ref {
	explicit Noisy_ref(const ::boundary_Noisy_ref &raw) noexcept : ::boundary_Noisy_ref(raw) {}
	uint64_t amount() const;
};
class Noisy : public ::snek::handle<Noisy, ::boundary_Noisy, ::boundary_Noisy_free> {
	friend struct ::snek::detail::factory;
	explicit Noisy(::boundary_Noisy *c_raw) noexcept : ::snek::handle<Noisy, ::boundary_Noisy, ::boundary_Noisy_free>(c_raw) {}
public:
	Noisy_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Noisy_ref c_ok{};
		auto c_status = ::boundary_Noisy_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Noisy::as_ref", ::boundary_status_message);
		return Noisy_ref(c_ok);
	}
	Noisy_ref as_ref() const && = delete;
	[[nodiscard]] static ::boundary::Noisy new_(uint64_t amount);
};
struct Vec_tuple_u16_bool_ref : ::boundary_Vec_tuple_u16_bool_ref {
	explicit Vec_tuple_u16_bool_ref(const ::boundary_Vec_tuple_u16_bool_ref &raw) noexcept : ::boundary_Vec_tuple_u16_bool_ref(raw) {}
	::std::size_t size() const noexcept { return ::boundary_Vec_tuple_u16_bool_ref_len(*this); }
	::boundary_tuple_u16_bool get(size_t index) const;
	[[nodiscard]] ::boundary::Vec_tuple_u16_bool clone() const;
};
class Vec_tuple_u16_bool : public ::snek::handle<Vec_tuple_u16_bool, ::boundary_Vec_tuple_u16_bool, ::boundary_Vec_tuple_u16_bool_free> {
	friend struct ::snek::detail::factory;
	explicit Vec_tuple_u16_bool(::boundary_Vec_tuple_u16_bool *c_raw) noexcept : ::snek::handle<Vec_tuple_u16_bool, ::boundary_Vec_tuple_u16_bool, ::boundary_Vec_tuple_u16_bool_free>(c_raw) {}
public:
	Vec_tuple_u16_bool_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Vec_tuple_u16_bool_ref c_ok{};
		auto c_status = ::boundary_Vec_tuple_u16_bool_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Vec_tuple_u16_bool::as_ref", ::boundary_status_message);
		return Vec_tuple_u16_bool_ref(c_ok);
	}
	Vec_tuple_u16_bool_ref as_ref() const && = delete;
	[[nodiscard]] static ::boundary::Vec_tuple_u16_bool new_(size_t room);
	void push(::boundary_tuple_u16_bool item);
	::boundary_option_tuple_u16_bool pop();
};
struct Bytes_ref : ::boundary_Bytes_ref {
	explicit Bytes_ref(const ::boundary_Bytes_ref &raw) noexcept : ::boundary_Bytes_ref(raw) {}
	::std::size_t size() const noexcept { return ::boundary_Bytes_ref_len(*this); }
	using guard = ::snek::hold_guard<const uint8_t, ::boundary_hold, ::boundary_hold_release, ::boundary_hold_ptr, ::boundary_hold_len>;
	guard hold() const { return guard(static_cast<const ::boundary_Bytes_ref &>(*this), ::boundary_Bytes_ref_hold); }
	template <class F>
	decltype(auto) with_bytes(F &&body) const {
		const guard held = hold();
		return ::std::invoke(::std::forward<F>(body), held.span());
	}
	[[nodiscard]] ::boundary::Bytes clone() const;
};
struct Bytes_mut : ::boundary_Bytes_mut {
	explicit Bytes_mut(const ::boundary_Bytes_mut &raw) noexcept : ::boundary_Bytes_mut(raw) {}
	Bytes_mut(const Bytes_mut &) = delete;
	Bytes_mut &operator=(const Bytes_mut &) = delete;
	Bytes_mut(Bytes_mut &&other) noexcept : ::boundary_Bytes_mut(::std::exchange(static_cast<::boundary_Bytes_mut &>(other), {})) {}
	Bytes_mut &operator=(Bytes_mut &&other) noexcept { static_cast<::boundary_Bytes_mut &>(*this) = ::std::exchange(static_cast<::boundary_Bytes_mut &>(other), {}); return *this; }
	::std::size_t size() const noexcept { return ::boundary_Bytes_mut_len(*this); }
	using guard = ::snek::hold_guard<uint8_t, ::boundary_hold, ::boundary_hold_release, ::boundary_hold_ptr, ::boundary_hold_len>;
	guard hold() const { return guard(static_cast<const ::boundary_Bytes_mut &>(*this), ::boundary_Bytes_mut_hold); }
	template <class F>
	decltype(auto) with_bytes(F &&body) const {
		const guard held = hold();
		return ::std::invoke(::std::forward<F>(body), held.span());
	}
};
class Bytes : public ::snek::handle<Bytes, ::boundary_Bytes, ::boundary_Bytes_free> {
	friend struct ::snek::detail::factory;
	explicit Bytes(::boundary_Bytes *c_raw) noexcept : ::snek::handle<Bytes, ::boundary_Bytes, ::boundary_Bytes_free>(c_raw) {}
public:
	Bytes_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Bytes_ref c_ok{};
		auto c_status = ::boundary_Bytes_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Bytes::as_ref", ::boundary_status_message);
		return Bytes_ref(c_ok);
	}
	Bytes_ref as_ref() const && = delete;
	static Bytes_ref view(::std::span<const uint8_t> own) noexcept { return Bytes_ref(::boundary_Bytes_view(own.data(), own.size())); }
	template<class R> requires (::std::ranges::range<R> && !::std::ranges::borrowed_range<R>) static Bytes_ref view(R &&) = delete;
	Bytes_mut as_mut() & SNEK_LIFETIMEBOUND {
		::boundary_Bytes_mut c_ok{};
		auto c_status = ::boundary_Bytes_as_mut(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Bytes::as_mut", ::boundary_status_message);
		return Bytes_mut(c_ok);
	}
	Bytes_mut as_mut() && = delete;
	static Bytes_mut view_mut(::std::span<uint8_t> own) noexcept { return Bytes_mut(::boundary_Bytes_view_mut(own.data(), own.size())); }
	template<class R> requires (::std::ranges::range<R> && !::std::ranges::borrowed_range<R>) static Bytes_mut view_mut(R &&) = delete;
	[[nodiscard]] static ::boundary::Bytes zeroed(size_t len);
};
struct String_ref : ::boundary_String_ref {
	explicit String_ref(const ::boundary_String_ref &raw) noexcept : ::boundary_String_ref(raw) {}
	::std::size_t size() const noexcept { return ::boundary_String_ref_len(*this); }
	using guard = ::snek::hold_guard<const char, ::boundary_hold, ::boundary_hold_release, ::boundary_hold_ptr, ::boundary_hold_len>;
	guard hold() const { return guard(static_cast<const ::boundary_String_ref &>(*this), ::boundary_String_ref_hold); }
	template <class F>
	decltype(auto) with_bytes(F &&body) const {
		const guard held = hold();
		return ::std::invoke(::std::forward<F>(body), held.span());
	}
	[[nodiscard]] ::boundary::String clone() const;
};
class String : public ::snek::handle<String, ::boundary_String, ::boundary_String_free> {
	friend struct ::snek::detail::factory;
	explicit String(::boundary_String *c_raw) noexcept : ::snek::handle<String, ::boundary_String, ::boundary_String_free>(c_raw) {}
public:
	String_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_String_ref c_ok{};
		auto c_status = ::boundary_String_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "String::as_ref", ::boundary_status_message);
		return String_ref(c_ok);
	}
	String_ref as_ref() const && = delete;
	static ::std::optional<String_ref> view(::std::string_view own) noexcept {
		::boundary_String_ref c_out;
		return ::boundary_String_view(own.data(), own.size(), &c_out) ? ::std::optional(String_ref(c_out)) : ::std::nullopt;
	}
	template<class R> requires (::std::ranges::range<R> && !::std::ranges::borrowed_range<R>) static ::std::optional<String_ref> view(R &&) = delete;
};
struct Vec_u32_ref : ::boundary_Vec_u32_ref {
	explicit Vec_u32_ref(const ::boundary_Vec_u32_ref &raw) noexcept : ::boundary_Vec_u32_ref(raw) {}
	::std::size_t size() const noexcept { return ::boundary_Vec_u32_ref_len(*this); }
	using guard = ::snek::hold_guard<const uint32_t, ::boundary_hold, ::boundary_hold_release, ::boundary_hold_ptr, ::boundary_hold_len>;
	guard hold() const { return guard(static_cast<const ::boundary_Vec_u32_ref &>(*this), ::boundary_Vec_u32_ref_hold); }
	[[nodiscard]] ::boundary::Vec_u32 clone() const;
};
class Vec_u32 : public ::snek::handle<Vec_u32, ::boundary_Vec_u32, ::boundary_Vec_u32_free> {
	friend struct ::snek::detail::factory;
	explicit Vec_u32(::boundary_Vec_u32 *c_raw) noexcept : ::snek::handle<Vec_u32, ::boundary_Vec_u32, ::boundary_Vec_u32_free>(c_raw) {}
public:
	Vec_u32_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Vec_u32_ref c_ok{};
		auto c_status = ::boundary_Vec_u32_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Vec_u32::as_ref", ::boundary_status_message);
		return Vec_u32_ref(c_ok);
	}
	Vec_u32_ref as_ref() const && = delete;
	static Vec_u32_ref view(::std::span<const uint32_t> own) noexcept { return Vec_u32_ref(::boundary_Vec_u32_view(own.data(), own.size())); }
	template<class R> requires (::std::ranges::range<R> && !::std::ranges::borrowed_range<R>) static Vec_u32_ref view(R &&) = delete;
	[[nodiscard]] static ::boundary::Vec_u32 zeroed(size_t len);
};
struct Vec_Sample_ref : ::boundary_Vec_Sample_ref {
	explicit Vec_Sample_ref(const ::boundary_Vec_Sample_ref &raw) noexcept : ::boundary_Vec_Sample_ref(raw) {}
	::std::size_t size() const noexcept { return ::boundary_Vec_Sample_ref_len(*this); }
	::boundary_Sample get(size_t index) const;
	[[nodiscard]] ::boundary::Vec_Sample clone() const;
};
class Vec_Sample : public ::snek::handle<Vec_Sample, ::boundary_Vec_Sample, ::boundary_Vec_Sample_free> {
	friend struct ::snek::detail::factory;
	explicit Vec_Sample(::boundary_Vec_Sample *c_raw) noexcept : ::snek::handle<Vec_Sample, ::boundary_Vec_Sample, ::boundary_Vec_Sample_free>(c_raw) {}
public:
	Vec_Sample_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Vec_Sample_ref c_ok{};
		auto c_status = ::boundary_Vec_Sample_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Vec_Sample::as_ref", ::boundary_status_message);
		return Vec_Sample_ref(c_ok);
	}
	Vec_Sample_ref as_ref() const && = delete;
	[[nodiscard]] static ::boundary::Vec_Sample new_(size_t room);
	void push(::boundary_Sample item);
	::boundary_option_Sample pop();
};
struct Vec_Acked_ref : ::boundary_Vec_Acked_ref {
	explicit Vec_Acked_ref(const ::boundary_Vec_Acked_ref &raw) noexcept : ::boundary_Vec_Acked_ref(raw) {}
	::std::size_t size() const noexcept { return ::boundary_Vec_Acked_ref_len(*this); }
	::boundary_Acked get(size_t index) const;
	[[nodiscard]] ::boundary::Vec_Acked clone() const;
};
class Vec_Acked : public ::snek::handle<Vec_Acked, ::boundary_Vec_Acked, ::boundary_Vec_Acked_free> {
	friend struct ::snek::detail::factory;
	explicit Vec_Acked(::boundary_Vec_Acked *c_raw) noexcept : ::snek::handle<Vec_Acked, ::boundary_Vec_Acked, ::boundary_Vec_Acked_free>(c_raw) {}
public:
	Vec_Acked_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Vec_Acked_ref c_ok{};
		auto c_status = ::boundary_Vec_Acked_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Vec_Acked::as_ref", ::boundary_status_message);
		return Vec_Acked_ref(c_ok);
	}
	Vec_Acked_ref as_ref() const && = delete;
	[[nodiscard]] static ::boundary::Vec_Acked new_(size_t room);
	void push(::boundary_Acked item);
	::boundary_option_Acked pop();
};
struct Vec_Stamp_ref : ::boundary_Vec_Stamp_ref {
	explicit Vec_Stamp_ref(const ::boundary_Vec_Stamp_ref &raw) noexcept : ::boundary_Vec_Stamp_ref(raw) {}
	::std::size_t size() const noexcept { return ::boundary_Vec_Stamp_ref_len(*this); }
	::boundary_Stamp get(size_t index) const;
	[[nodiscard]] ::boundary::Vec_Stamp clone() const;
};
class Vec_Stamp : public ::snek::handle<Vec_Stamp, ::boundary_Vec_Stamp, ::boundary_Vec_Stamp_free> {
	friend struct ::snek::detail::factory;
	explicit Vec_Stamp(::boundary_Vec_Stamp *c_raw) noexcept : ::snek::handle<Vec_Stamp, ::boundary_Vec_Stamp, ::boundary_Vec_Stamp_free>(c_raw) {}
public:
	Vec_Stamp_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Vec_Stamp_ref c_ok{};
		auto c_status = ::boundary_Vec_Stamp_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Vec_Stamp::as_ref", ::boundary_status_message);
		return Vec_Stamp_ref(c_ok);
	}
	Vec_Stamp_ref as_ref() const && = delete;
	[[nodiscard]] static ::boundary::Vec_Stamp new_(size_t room);
	void push(::boundary_Stamp item);
	::boundary_option_Stamp pop();
};
struct Vec_Shelf_ref : ::boundary_Vec_Shelf_ref {
	explicit Vec_Shelf_ref(const ::boundary_Vec_Shelf_ref &raw) noexcept : ::boundary_Vec_Shelf_ref(raw) {}
	::std::size_t size() const noexcept { return ::boundary_Vec_Shelf_ref_len(*this); }
	::boundary::Shelf_ref get(size_t index) const;
};
class Vec_Shelf : public ::snek::handle<Vec_Shelf, ::boundary_Vec_Shelf, ::boundary_Vec_Shelf_free> {
	friend struct ::snek::detail::factory;
	explicit Vec_Shelf(::boundary_Vec_Shelf *c_raw) noexcept : ::snek::handle<Vec_Shelf, ::boundary_Vec_Shelf, ::boundary_Vec_Shelf_free>(c_raw) {}
public:
	Vec_Shelf_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Vec_Shelf_ref c_ok{};
		auto c_status = ::boundary_Vec_Shelf_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Vec_Shelf::as_ref", ::boundary_status_message);
		return Vec_Shelf_ref(c_ok);
	}
	Vec_Shelf_ref as_ref() const && = delete;
	[[nodiscard]] static ::boundary::Vec_Shelf new_(size_t room);
	void push(::boundary::Shelf &&item);
	[[nodiscard]] ::std::optional<::boundary::Shelf> pop();
};
struct Vec_String_ref : ::boundary_Vec_String_ref {
	explicit Vec_String_ref(const ::boundary_Vec_String_ref &raw) noexcept : ::boundary_Vec_String_ref(raw) {}
	::std::size_t size() const noexcept { return ::boundary_Vec_String_ref_len(*this); }
	::boundary::String_ref get(size_t index) const;
	[[nodiscard]] ::boundary::Vec_String clone() const;
};
class Vec_String : public ::snek::handle<Vec_String, ::boundary_Vec_String, ::boundary_Vec_String_free> {
	friend struct ::snek::detail::factory;
	explicit Vec_String(::boundary_Vec_String *c_raw) noexcept : ::snek::handle<Vec_String, ::boundary_Vec_String, ::boundary_Vec_String_free>(c_raw) {}
public:
	Vec_String_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Vec_String_ref c_ok{};
		auto c_status = ::boundary_Vec_String_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Vec_String::as_ref", ::boundary_status_message);
		return Vec_String_ref(c_ok);
	}
	Vec_String_ref as_ref() const && = delete;
	[[nodiscard]] static ::boundary::Vec_String new_(size_t room);
	void push(::boundary::String &&item);
	[[nodiscard]] ::std::optional<::boundary::String> pop();
};
struct Vec_Wide_ref : ::boundary_Vec_Wide_ref {
	explicit Vec_Wide_ref(const ::boundary_Vec_Wide_ref &raw) noexcept : ::boundary_Vec_Wide_ref(raw) {}
	::std::size_t size() const noexcept { return ::boundary_Vec_Wide_ref_len(*this); }
	::boundary_Wide get(size_t index) const;
	[[nodiscard]] ::boundary::Vec_Wide clone() const;
};
class Vec_Wide : public ::snek::handle<Vec_Wide, ::boundary_Vec_Wide, ::boundary_Vec_Wide_free> {
	friend struct ::snek::detail::factory;
	explicit Vec_Wide(::boundary_Vec_Wide *c_raw) noexcept : ::snek::handle<Vec_Wide, ::boundary_Vec_Wide, ::boundary_Vec_Wide_free>(c_raw) {}
public:
	Vec_Wide_ref as_ref() const & SNEK_LIFETIMEBOUND {
		::boundary_Vec_Wide_ref c_ok{};
		auto c_status = ::boundary_Vec_Wide_as_ref(this->c_raw(), &c_ok);
		::snek::detail::check(c_status, "Vec_Wide::as_ref", ::boundary_status_message);
		return Vec_Wide_ref(c_ok);
	}
	Vec_Wide_ref as_ref() const && = delete;
	[[nodiscard]] static ::boundary::Vec_Wide new_(size_t room);
	void push(::boundary_Wide item);
	::boundary_option_Wide pop();
};
uint32_t Column_into_u32(::boundary_Column self);
[[nodiscard]] ::std::expected<::boundary_Column, ::std::monostate> Column_try_from_u32(uint32_t value);
::boundary_option_Acked Acked_new(uint64_t packet, uint16_t size);
uint64_t Acked_packet(::boundary_Acked self);
uint16_t Acked_size(::boundary_Acked self);
bool Address_is_none(::boundary_Address self);
::boundary_Address Address_none();
[[nodiscard]] ::boundary::String Stamp_debug(::boundary_Stamp self);
::boundary_Sample Sample_moved(::boundary_Sample self, uint64_t by);
::boundary_Sample Sample_new(uint64_t at, int16_t level);
void Sample_raise(::boundary_Sample & self, int16_t by);
[[nodiscard]] ::boundary::String Sample_debug(::boundary_Sample self);
void Wide_grow(::boundary_Wide & self);
uint64_t Wide_low(::boundary_Wide self);
[[nodiscard]] ::boundary::String Wide_debug(::boundary_Wide self);
uint8_t Code_gap(::boundary_Code self);
[[nodiscard]] ::std::expected<::boundary_Code, ::boundary_NoCode> Code_try_from_array_u8_2(::boundary_array_u8_2 value);
::boundary_tuple_u8_u8 Code_into_tuple_u8_u8(::boundary_Code self);
[[nodiscard]] ::std::expected<::boundary_Code, ::boundary_NoCode> Code_try_from_bytes(::boundary::Bytes_ref value);
size_t Signal_size(::boundary_Signal self);
[[nodiscard]] ::boundary::String Refused_debug(::boundary_Refused self);
[[nodiscard]] ::boundary::String Only_debug(::boundary_Only self);
[[nodiscard]] ::boundary::String Fault_debug(::boundary_Fault self);
[[nodiscard]] ::boundary::String NoCode_debug(::boundary_NoCode self);
::boundary_tuple_bool_bool asked(::boundary_tuple_u16_bool first, ::boundary_tuple_u16_bool second, const ::snek::callback<bool(::boundary_tuple_u16_bool)> &ask);
uint8_t mask(::boundary_Column column);
uint64_t remaining(uint64_t now, uint64_t start, uint64_t timeout);
size_t count_if(::boundary::Bytes_ref bytes, const ::snek::callback<bool(uint8_t)> &test);
uint64_t deposit(uint64_t amount);
::boundary_option_u32 first_digit(::boundary::String_ref text);
void reverse(const ::boundary::Bytes_mut &bytes);
uint64_t operators(::boundary::Bytes_ref bytes);
uint64_t vectors(::boundary::Bytes_ref bytes);
uint64_t zoo(::boundary::Bytes_ref bytes);
uint64_t levels(::boundary::Bytes_ref bytes);
uint32_t halvings(uint64_t number);
size_t logged(::boundary::Journal &log, ::boundary::Bytes_ref line, ::boundary::Vec_tuple_u16_bool &&ports);
[[nodiscard]] ::std::expected<::boundary::Route, ::boundary_tuple_u16_bool> opened(::boundary::Route &&route, uint16_t least);
uint64_t count_cases(::boundary::Bytes_ref bytes);
uint64_t deposit_cases(::boundary::Bytes_ref bytes);
uint64_t digit_cases(::boundary::Bytes_ref bytes);
uint64_t mask_cases(::boundary::Bytes_ref bytes);
uint64_t remaining_cases(::boundary::Bytes_ref bytes);
uint64_t reverse_cases(::boundary::Bytes_ref bytes);
::boundary::Vec_Acked_ref after(::boundary::Vec_Acked_ref acks, size_t count);
uint64_t crossing_cases(::boundary::Bytes_ref bytes);
[[nodiscard]] ::std::optional<::boundary::Bytes> cut(::boundary::Bytes &bytes, size_t at);
[[nodiscard]] ::std::expected<::boundary_Signal, ::boundary_Refused> decode(::boundary::Bytes_ref bytes);
void encode(::boundary_Signal signal, ::boundary::Bytes &out_);
[[nodiscard]] ::boundary::Bytes extended(::boundary::Bytes &&first, ::boundary::Bytes_ref second);
void halve(::boundary::Vec_Acked &acks);
::boundary_Only swapped(::boundary_Only it);
[[nodiscard]] ::boundary::Event turned(::boundary::Event &&event);
uint64_t unused(::boundary::Vec_Acked_ref acks);
uint64_t weight(::boundary::Event &&event);
uint64_t direct_cases(::boundary::Bytes_ref bytes);
uint64_t hash(::boundary::Bytes_ref bytes);
[[nodiscard]] ::boundary::Journal joined(::std::optional<::boundary::Journal> &&first, ::std::optional<::boundary::Journal_ref> second);
uint64_t owned_cases(::boundary::Bytes_ref bytes);
[[nodiscard]] ::boundary::Bag bag();
::std::optional<::boundary::Bytes_ref> last(::boundary::Bag_ref bag);
[[nodiscard]] ::std::expected<uint32_t, ::boundary_Fault> latest(::boundary::Vec_Stamp_ref stamps);
::boundary_Stamp paid(::boundary_Stamp stamp, uint32_t days);
uint64_t parcels_cases(::boundary::Bytes_ref bytes);
uint16_t price(::boundary_Weight weight);
size_t put(::boundary::Bag &bag, ::boundary::Bytes_ref thing);
[[nodiscard]] ::boundary::Slip slip(const ::boundary::Bytes &bytes);
uint64_t slip_number(::boundary::Slip &&slip);
[[nodiscard]] ::std::expected<::boundary_Weight, ::boundary_Fault> weighed(uint16_t grams);
uint64_t drawer_number(::boundary::Drawer_ref it);
uint64_t sash_number(::boundary_Sash it);
uint64_t sole_number(::boundary_Sole it);
void add_sample(::boundary::Vec_Sample &samples, ::boundary_Sample sample);
[[nodiscard]] ::boundary::Vec_Sample chosen(::boundary::Vec_Sample &&samples, const ::snek::callback<::boundary_option_Sample(::boundary_Sample, ::boundary_tuple_u8_array_u8_2)> &choose);
[[nodiscard]] ::std::tuple<uint32_t, ::boundary::Bytes, ::boundary_result_usize_usize> coded(::boundary::Bytes_ref bytes, ::boundary_array_u8_4 key, size_t room);
[[nodiscard]] ::std::optional<::boundary::Shelf> last_shelf(::boundary::Vec_Shelf &&shelves);
[[nodiscard]] ::boundary::Bytes piped(::boundary::Bytes_ref bytes, const ::snek::callback<::boundary::Bytes(::boundary::Bytes)> &pipe);
void repeat(::boundary::String &text);
uint64_t samples_number(::boundary::Vec_Sample_ref samples);
::boundary_Scale scaled(::boundary_Scale it);
[[nodiscard]] ::boundary::Message sent(::boundary::Message &&message, const ::snek::callback<::std::expected<::boundary::Message, ::boundary::String>(::boundary::Message, ::boundary_Column)> &send);
[[nodiscard]] ::boundary::String sentence(::boundary::Vec_String &&words);
[[nodiscard]] ::boundary::Vec_Shelf shelves(::boundary::Bytes_ref bytes);
void turn(::boundary::Kind &kind);
uint64_t values_cases(::boundary::Bytes_ref bytes);
::boundary_option_Wide widest(::boundary::Vec_Wide &&all);
[[nodiscard]] ::boundary::Vec_String words(::boundary::String_ref text);
} // namespace boundary
inline bool operator==(const ::boundary_Acked &one, const ::boundary_Acked &other) {
	return ::boundary_Acked_eq(one, other);
}
template <>
struct std::hash<::boundary_Acked> {
	size_t operator()(const ::boundary_Acked &it) const {
	return ::boundary_Acked_hash(it);
	}
};
inline bool operator==(const ::boundary_Stamp &one, const ::boundary_Stamp &other) {
	return ::boundary_Stamp_eq(one, other);
}
template <>
struct std::hash<::boundary_Stamp> {
	size_t operator()(const ::boundary_Stamp &it) const {
	return ::boundary_Stamp_hash(it);
	}
};
namespace boundary {
inline bool operator==(const ::boundary::Vec_tuple_u16_bool_ref &one, const ::boundary::Vec_tuple_u16_bool_ref &other) {
	bool c_ok{};
	auto c_status = ::boundary_Vec_tuple_u16_bool_eq(one, other, &c_ok);
	::snek::detail::check(c_status, "boundary::Vec_tuple_u16_bool_ref: operator==", ::boundary_status_message);
	return c_ok;
}
} // namespace
template <>
struct std::hash<::boundary::Vec_tuple_u16_bool_ref> {
	size_t operator()(const ::boundary::Vec_tuple_u16_bool_ref &it) const {
	uint64_t c_ok{};
	auto c_status = ::boundary_Vec_tuple_u16_bool_hash(it, &c_ok);
	::snek::detail::check(c_status, "boundary::Vec_tuple_u16_bool_ref: std::hash", ::boundary_status_message);
	return c_ok;
	}
};
namespace boundary {
inline bool operator==(const ::boundary::Bytes_ref &one, const ::boundary::Bytes_ref &other) {
	bool c_ok{};
	auto c_status = ::boundary_Bytes_eq(one, other, &c_ok);
	::snek::detail::check(c_status, "boundary::Bytes_ref: operator==", ::boundary_status_message);
	return c_ok;
}
} // namespace
template <>
struct std::hash<::boundary::Bytes_ref> {
	size_t operator()(const ::boundary::Bytes_ref &it) const {
	uint64_t c_ok{};
	auto c_status = ::boundary_Bytes_hash(it, &c_ok);
	::snek::detail::check(c_status, "boundary::Bytes_ref: std::hash", ::boundary_status_message);
	return c_ok;
	}
};
namespace boundary {
inline bool operator==(const ::boundary::String_ref &one, const ::boundary::String_ref &other) {
	bool c_ok{};
	auto c_status = ::boundary_String_eq(one, other, &c_ok);
	::snek::detail::check(c_status, "boundary::String_ref: operator==", ::boundary_status_message);
	return c_ok;
}
} // namespace
template <>
struct std::hash<::boundary::String_ref> {
	size_t operator()(const ::boundary::String_ref &it) const {
	uint64_t c_ok{};
	auto c_status = ::boundary_String_hash(it, &c_ok);
	::snek::detail::check(c_status, "boundary::String_ref: std::hash", ::boundary_status_message);
	return c_ok;
	}
};
namespace boundary {
inline bool operator==(const ::boundary::Vec_u32_ref &one, const ::boundary::Vec_u32_ref &other) {
	bool c_ok{};
	auto c_status = ::boundary_Vec_u32_eq(one, other, &c_ok);
	::snek::detail::check(c_status, "boundary::Vec_u32_ref: operator==", ::boundary_status_message);
	return c_ok;
}
} // namespace
template <>
struct std::hash<::boundary::Vec_u32_ref> {
	size_t operator()(const ::boundary::Vec_u32_ref &it) const {
	uint64_t c_ok{};
	auto c_status = ::boundary_Vec_u32_hash(it, &c_ok);
	::snek::detail::check(c_status, "boundary::Vec_u32_ref: std::hash", ::boundary_status_message);
	return c_ok;
	}
};
namespace boundary {
inline bool operator==(const ::boundary::Vec_Acked_ref &one, const ::boundary::Vec_Acked_ref &other) {
	bool c_ok{};
	auto c_status = ::boundary_Vec_Acked_eq(one, other, &c_ok);
	::snek::detail::check(c_status, "boundary::Vec_Acked_ref: operator==", ::boundary_status_message);
	return c_ok;
}
} // namespace
template <>
struct std::hash<::boundary::Vec_Acked_ref> {
	size_t operator()(const ::boundary::Vec_Acked_ref &it) const {
	uint64_t c_ok{};
	auto c_status = ::boundary_Vec_Acked_hash(it, &c_ok);
	::snek::detail::check(c_status, "boundary::Vec_Acked_ref: std::hash", ::boundary_status_message);
	return c_ok;
	}
};
namespace boundary {
inline bool operator==(const ::boundary::Vec_Stamp_ref &one, const ::boundary::Vec_Stamp_ref &other) {
	bool c_ok{};
	auto c_status = ::boundary_Vec_Stamp_eq(one, other, &c_ok);
	::snek::detail::check(c_status, "boundary::Vec_Stamp_ref: operator==", ::boundary_status_message);
	return c_ok;
}
} // namespace
template <>
struct std::hash<::boundary::Vec_Stamp_ref> {
	size_t operator()(const ::boundary::Vec_Stamp_ref &it) const {
	uint64_t c_ok{};
	auto c_status = ::boundary_Vec_Stamp_hash(it, &c_ok);
	::snek::detail::check(c_status, "boundary::Vec_Stamp_ref: std::hash", ::boundary_status_message);
	return c_ok;
	}
};
namespace boundary {
inline bool operator==(const ::boundary::Vec_String_ref &one, const ::boundary::Vec_String_ref &other) {
	bool c_ok{};
	auto c_status = ::boundary_Vec_String_eq(one, other, &c_ok);
	::snek::detail::check(c_status, "boundary::Vec_String_ref: operator==", ::boundary_status_message);
	return c_ok;
}
} // namespace
template <>
struct std::hash<::boundary::Vec_String_ref> {
	size_t operator()(const ::boundary::Vec_String_ref &it) const {
	uint64_t c_ok{};
	auto c_status = ::boundary_Vec_String_hash(it, &c_ok);
	::snek::detail::check(c_status, "boundary::Vec_String_ref: std::hash", ::boundary_status_message);
	return c_ok;
	}
};
