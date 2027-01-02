const char *boundary_status_message(snek_status status);

typedef struct boundary_hold {
	uint64_t room[7];
} boundary_hold;

snek_status boundary_hold_release(boundary_hold *held);

const void *boundary_hold_ptr(const boundary_hold *held);

size_t boundary_hold_len(const boundary_hold *held);

typedef struct boundary_Journal boundary_Journal;

typedef struct boundary_Journal_ref {
	uint64_t _snek_opaque[4];
} boundary_Journal_ref;

static inline bool boundary_Journal_ref_is_some(boundary_Journal_ref it);

typedef struct boundary_Route boundary_Route;

typedef struct boundary_Route_ref {
	uint64_t _snek_opaque[4];
} boundary_Route_ref;

static inline bool boundary_Route_ref_is_some(boundary_Route_ref it);

typedef struct boundary_Event boundary_Event;

typedef struct boundary_Event_ref {
	uint64_t _snek_opaque[4];
} boundary_Event_ref;

static inline bool boundary_Event_ref_is_some(boundary_Event_ref it);

typedef struct boundary_Counter boundary_Counter;

typedef struct boundary_Counter_ref {
	uint64_t _snek_opaque[4];
} boundary_Counter_ref;

static inline bool boundary_Counter_ref_is_some(boundary_Counter_ref it);

typedef struct boundary_Reader boundary_Reader;

typedef struct boundary_Reader_ref {
	uint64_t _snek_opaque[4];
} boundary_Reader_ref;

static inline bool boundary_Reader_ref_is_some(boundary_Reader_ref it);

typedef struct boundary_Vault boundary_Vault;

typedef struct boundary_Vault_ref {
	uint64_t _snek_opaque[4];
} boundary_Vault_ref;

static inline bool boundary_Vault_ref_is_some(boundary_Vault_ref it);

typedef struct boundary_Bag boundary_Bag;

typedef struct boundary_Bag_ref {
	uint64_t _snek_opaque[4];
} boundary_Bag_ref;

static inline bool boundary_Bag_ref_is_some(boundary_Bag_ref it);

typedef struct boundary_Slip boundary_Slip;

typedef struct boundary_Slip_ref {
	uint64_t _snek_opaque[4];
} boundary_Slip_ref;

static inline bool boundary_Slip_ref_is_some(boundary_Slip_ref it);

typedef struct boundary_Drawer boundary_Drawer;

typedef struct boundary_Drawer_ref {
	uint64_t _snek_opaque[4];
} boundary_Drawer_ref;

static inline bool boundary_Drawer_ref_is_some(boundary_Drawer_ref it);

typedef struct boundary_Shelf boundary_Shelf;

typedef struct boundary_Shelf_ref {
	uint64_t _snek_opaque[4];
} boundary_Shelf_ref;

static inline bool boundary_Shelf_ref_is_some(boundary_Shelf_ref it);

typedef struct boundary_Message boundary_Message;

typedef struct boundary_Message_ref {
	uint64_t _snek_opaque[4];
} boundary_Message_ref;

static inline bool boundary_Message_ref_is_some(boundary_Message_ref it);

typedef struct boundary_Kind boundary_Kind;

typedef struct boundary_Kind_ref {
	uint64_t _snek_opaque[4];
} boundary_Kind_ref;

static inline bool boundary_Kind_ref_is_some(boundary_Kind_ref it);

typedef struct boundary_Noisy boundary_Noisy;

typedef struct boundary_Noisy_ref {
	uint64_t _snek_opaque[4];
} boundary_Noisy_ref;

static inline bool boundary_Noisy_ref_is_some(boundary_Noisy_ref it);

typedef struct boundary_Vec_tuple_u16_bool boundary_Vec_tuple_u16_bool;

typedef struct boundary_Vec_tuple_u16_bool_ref {
	uint64_t _snek_opaque[4];
} boundary_Vec_tuple_u16_bool_ref;

static inline bool boundary_Vec_tuple_u16_bool_ref_is_some(boundary_Vec_tuple_u16_bool_ref it);

static inline size_t boundary_Vec_tuple_u16_bool_ref_len(boundary_Vec_tuple_u16_bool_ref it);

typedef struct boundary_Bytes boundary_Bytes;

typedef struct boundary_Bytes_ref {
	uint64_t _snek_opaque[4];
} boundary_Bytes_ref;

static inline bool boundary_Bytes_ref_is_some(boundary_Bytes_ref it);

static inline size_t boundary_Bytes_ref_len(boundary_Bytes_ref it);

BOUNDARY_MUST_USE snek_status boundary_Bytes_ref_hold(boundary_Bytes_ref self, boundary_hold *held);

typedef struct boundary_Bytes_mut {
	uint64_t _snek_opaque[4];
} boundary_Bytes_mut;

static inline bool boundary_Bytes_mut_is_some(boundary_Bytes_mut it);

static inline size_t boundary_Bytes_mut_len(boundary_Bytes_mut it);

BOUNDARY_MUST_USE snek_status boundary_Bytes_mut_hold(boundary_Bytes_mut self, boundary_hold *held);

typedef struct boundary_String boundary_String;

typedef struct boundary_String_ref {
	uint64_t _snek_opaque[4];
} boundary_String_ref;

static inline bool boundary_String_ref_is_some(boundary_String_ref it);

static inline size_t boundary_String_ref_len(boundary_String_ref it);

BOUNDARY_MUST_USE snek_status boundary_String_ref_hold(boundary_String_ref self, boundary_hold *held);

typedef struct boundary_Vec_u32 boundary_Vec_u32;

typedef struct boundary_Vec_u32_ref {
	uint64_t _snek_opaque[4];
} boundary_Vec_u32_ref;

static inline bool boundary_Vec_u32_ref_is_some(boundary_Vec_u32_ref it);

static inline size_t boundary_Vec_u32_ref_len(boundary_Vec_u32_ref it);

BOUNDARY_MUST_USE snek_status boundary_Vec_u32_ref_hold(boundary_Vec_u32_ref self, boundary_hold *held);

typedef struct boundary_Vec_Sample boundary_Vec_Sample;

typedef struct boundary_Vec_Sample_ref {
	uint64_t _snek_opaque[4];
} boundary_Vec_Sample_ref;

static inline bool boundary_Vec_Sample_ref_is_some(boundary_Vec_Sample_ref it);

static inline size_t boundary_Vec_Sample_ref_len(boundary_Vec_Sample_ref it);

typedef struct boundary_Vec_Acked boundary_Vec_Acked;

typedef struct boundary_Vec_Acked_ref {
	uint64_t _snek_opaque[4];
} boundary_Vec_Acked_ref;

static inline bool boundary_Vec_Acked_ref_is_some(boundary_Vec_Acked_ref it);

static inline size_t boundary_Vec_Acked_ref_len(boundary_Vec_Acked_ref it);

typedef struct boundary_Vec_Stamp boundary_Vec_Stamp;

typedef struct boundary_Vec_Stamp_ref {
	uint64_t _snek_opaque[4];
} boundary_Vec_Stamp_ref;

static inline bool boundary_Vec_Stamp_ref_is_some(boundary_Vec_Stamp_ref it);

static inline size_t boundary_Vec_Stamp_ref_len(boundary_Vec_Stamp_ref it);

typedef struct boundary_Vec_Shelf boundary_Vec_Shelf;

typedef struct boundary_Vec_Shelf_ref {
	uint64_t _snek_opaque[4];
} boundary_Vec_Shelf_ref;

static inline bool boundary_Vec_Shelf_ref_is_some(boundary_Vec_Shelf_ref it);

static inline size_t boundary_Vec_Shelf_ref_len(boundary_Vec_Shelf_ref it);

typedef struct boundary_Vec_String boundary_Vec_String;

typedef struct boundary_Vec_String_ref {
	uint64_t _snek_opaque[4];
} boundary_Vec_String_ref;

static inline bool boundary_Vec_String_ref_is_some(boundary_Vec_String_ref it);

static inline size_t boundary_Vec_String_ref_len(boundary_Vec_String_ref it);

typedef struct boundary_Vec_Wide boundary_Vec_Wide;

typedef struct boundary_Vec_Wide_ref {
	uint64_t _snek_opaque[4];
} boundary_Vec_Wide_ref;

static inline bool boundary_Vec_Wide_ref_is_some(boundary_Vec_Wide_ref it);

static inline size_t boundary_Vec_Wide_ref_len(boundary_Vec_Wide_ref it);

typedef int32_t boundary_Signal_tag;
enum {
	BOUNDARY_SIGNAL_IDLE = 0,
	BOUNDARY_SIGNAL_LEVEL = 1,
	BOUNDARY_SIGNAL_SPAN = 2,
	BOUNDARY_SIGNAL_AT = 3,
	BOUNDARY_SIGNAL_NEAR = 4,
	BOUNDARY_SIGNAL_WIDE = 5,
};

typedef int32_t boundary_Refused;
enum {
	BOUNDARY_REFUSED_SHORT = 3,
	BOUNDARY_REFUSED_UNKNOWN = 7,
};

typedef int32_t boundary_Only_tag;
enum {
	BOUNDARY_ONLY_PAIR = 0,
};

typedef int32_t boundary_Fault;
enum {
	BOUNDARY_FAULT_UNPAID = 2,
	BOUNDARY_FAULT_HEAVY = 5,
};

typedef int32_t boundary_Sole;
enum {
	BOUNDARY_SOLE_HERE = 0,
};

typedef int32_t boundary_NoCode_tag;
enum {
	BOUNDARY_NOCODE_LENGTH = 0,
	BOUNDARY_NOCODE_ORDER = 1,
};

typedef int32_t boundary_Event_Kind;
enum {
	BOUNDARY_EVENT_KIND_CLOSED = 0,
	BOUNDARY_EVENT_KIND_DATA = 1,
	BOUNDARY_EVENT_KIND_NOTED = 2,
};

typedef int32_t boundary_Slip_Kind;
enum {
	BOUNDARY_SLIP_KIND_BLANK = 0,
	BOUNDARY_SLIP_KIND_WRITTEN = 1,
};

typedef int32_t boundary_Kind_Kind;
enum {
	BOUNDARY_KIND_KIND_PLAIN = 0,
	BOUNDARY_KIND_KIND_TAGGED = 1,
	BOUNDARY_KIND_KIND_LEVELS = 2,
};

typedef struct boundary_array_u16_3 {
	uint16_t items[3];
} boundary_array_u16_3;

typedef struct boundary_array_u8_2 {
	uint8_t items[2];
} boundary_array_u8_2;

typedef struct boundary_array_u8_4 {
	uint8_t items[4];
} boundary_array_u8_4;

typedef struct boundary_Acked {
	uint64_t opaque[2];
} boundary_Acked;

typedef struct boundary_option_Acked {
	bool some;
	boundary_Acked value;
} boundary_option_Acked;

typedef struct boundary_Column {
	uint32_t opaque[1];
} boundary_Column;

typedef struct boundary_option_Column {
	bool some;
	boundary_Column value;
} boundary_option_Column;

typedef struct boundary_Pane {
	uint16_t width;
	uint32_t height;
} boundary_Pane;

typedef struct boundary_option_Pane {
	bool some;
	boundary_Pane value;
} boundary_option_Pane;

typedef struct boundary_Sample {
	bool is_last;
	uint64_t at;
	int16_t level;
} boundary_Sample;

typedef struct boundary_option_Sample {
	bool some;
	boundary_Sample value;
} boundary_option_Sample;

typedef struct boundary_Sash {
	boundary_option_Pane left;
	boundary_Pane right;
} boundary_Sash;

typedef struct boundary_option_Sash {
	bool some;
	boundary_Sash value;
} boundary_option_Sash;

typedef struct boundary_Signal_Level {
	uint32_t _0;
} boundary_Signal_Level;

typedef struct boundary_Signal_Span {
	uint64_t start;
	uint16_t len;
} boundary_Signal_Span;

typedef struct boundary_Signal_At {
	boundary_Column _0;
} boundary_Signal_At;

typedef struct boundary_Signal_Near {
	boundary_option_Column _0;
	bool _1;
} boundary_Signal_Near;

typedef struct boundary_Signal_Wide {
	snek_u128 _0;
} boundary_Signal_Wide;

typedef struct boundary_Signal {
	boundary_Signal_tag tag;
	union {
		boundary_Signal_Level level;
		boundary_Signal_Span span;
		boundary_Signal_At at;
		boundary_Signal_Near near;
		boundary_Signal_Wide wide;
	};
} boundary_Signal;

typedef struct boundary_option_Signal {
	bool some;
	boundary_Signal value;
} boundary_option_Signal;

typedef struct boundary_Stamp {
	bool is_paid;
	uint32_t day;
} boundary_Stamp;

typedef struct boundary_option_Stamp {
	bool some;
	boundary_Stamp value;
} boundary_option_Stamp;

typedef struct boundary_Wide {
	uint8_t small;
	snek_u128 number;
} boundary_Wide;

typedef struct boundary_option_Wide {
	bool some;
	boundary_Wide value;
} boundary_option_Wide;

typedef struct boundary_tuple_u16_Column {
	uint16_t _0;
	boundary_Column _1;
} boundary_tuple_u16_Column;

typedef struct boundary_option_tuple_u16_Column {
	bool some;
	boundary_tuple_u16_Column value;
} boundary_option_tuple_u16_Column;

typedef struct boundary_tuple_u16_bool {
	uint16_t _0;
	bool _1;
} boundary_tuple_u16_bool;

typedef struct boundary_option_tuple_u16_bool {
	bool some;
	boundary_tuple_u16_bool value;
} boundary_option_tuple_u16_bool;

typedef struct boundary_tuple_u8_bool {
	uint8_t _0;
	bool _1;
} boundary_tuple_u8_bool;

typedef struct boundary_option_tuple_u8_bool {
	bool some;
	boundary_tuple_u8_bool value;
} boundary_option_tuple_u8_bool;

typedef struct boundary_option_u32 {
	bool some;
	uint32_t value;
} boundary_option_u32;

typedef struct boundary_option_u8 {
	bool some;
	uint8_t value;
} boundary_option_u8;

typedef struct boundary_result_usize_usize {
	bool ok;
	size_t value;
	size_t error;
} boundary_result_usize_usize;

typedef struct boundary_tuple_bool_bool {
	bool _0;
	bool _1;
} boundary_tuple_bool_bool;

typedef struct boundary_tuple_u8_array_u8_2 {
	uint8_t _0;
	boundary_array_u8_2 _1;
} boundary_tuple_u8_array_u8_2;

typedef struct boundary_tuple_u8_u8 {
	uint8_t _0;
	uint8_t _1;
} boundary_tuple_u8_u8;

typedef struct boundary_Address {
	uint64_t opaque[1];
} boundary_Address;

typedef struct boundary_Weight {
	uint16_t opaque[1];
} boundary_Weight;

typedef struct boundary_Scale {
	uint8_t _0;
	float _1;
	boundary_array_u16_3 _2;
} boundary_Scale;

typedef struct boundary_Code {
	uint8_t opaque[2];
} boundary_Code;

typedef struct boundary_Only_Pair {
	uint8_t _0;
	uint32_t _1;
} boundary_Only_Pair;

typedef struct boundary_Only {
	boundary_Only_tag tag;
	union {
		boundary_Only_Pair pair;
	};
} boundary_Only;

typedef struct boundary_NoCode_Length {
	size_t _0;
} boundary_NoCode_Length;

typedef struct boundary_NoCode_Order {
	uint8_t low;
	uint8_t high;
} boundary_NoCode_Order;

typedef struct boundary_NoCode {
	boundary_NoCode_tag tag;
	union {
		boundary_NoCode_Length length;
		boundary_NoCode_Order order;
	};
} boundary_NoCode;

void boundary_Journal_free(boundary_Journal *self);

BOUNDARY_MUST_USE snek_status boundary_Journal_as_ref(const boundary_Journal *self, boundary_Journal_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Journal_append(boundary_Journal *self, boundary_Journal *other);

BOUNDARY_MUST_USE snek_status boundary_Journal_bytes(boundary_Journal_ref self, boundary_Bytes_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Journal_bytes_mut(boundary_Journal *self, boundary_Bytes_mut *out);

BOUNDARY_MUST_USE snek_status boundary_Journal_finish(boundary_Journal *self, uint64_t *out);

BOUNDARY_MUST_USE boundary_Journal *boundary_Journal_new(void);

BOUNDARY_MUST_USE snek_status boundary_Journal_push(boundary_Journal *self, uint8_t byte);

BOUNDARY_MUST_USE snek_status boundary_Journal_reader(const boundary_Journal *self, boundary_Reader **out);

BOUNDARY_MUST_USE snek_status boundary_Journal_take(boundary_Journal *self, boundary_Journal **out);

void boundary_Route_free(boundary_Route *self);

BOUNDARY_MUST_USE snek_status boundary_Route_as_ref(const boundary_Route *self, boundary_Route_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Route_debug(boundary_Route_ref self, boundary_String **out);

BOUNDARY_MUST_USE snek_status boundary_Route_from_fields(boundary_tuple_u16_bool port, boundary_Vec_tuple_u16_bool *others, boundary_Sample sample, boundary_Route **out);

BOUNDARY_MUST_USE snek_status boundary_Route_get_port(boundary_Route_ref self, boundary_tuple_u16_bool *out);

BOUNDARY_MUST_USE snek_status boundary_Route_get_others(boundary_Route_ref self, boundary_Vec_tuple_u16_bool_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Route_get_sample(boundary_Route_ref self, boundary_Sample *out);

BOUNDARY_MUST_USE snek_status boundary_Route_into_fields(boundary_Route *self, boundary_tuple_u16_bool *out0, boundary_Vec_tuple_u16_bool **out1, boundary_Sample *out2);

BOUNDARY_MUST_USE snek_status boundary_Route_clone(boundary_Route_ref self, boundary_Route **out);

void boundary_Event_free(boundary_Event *self);

BOUNDARY_MUST_USE snek_status boundary_Event_as_ref(const boundary_Event *self, boundary_Event_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Event_which(boundary_Event_ref self, boundary_Event_Kind *out);

BOUNDARY_MUST_USE boundary_Event *boundary_Event_new_closed(void);

BOUNDARY_MUST_USE snek_status boundary_Event_new_data(boundary_Bytes *value, boundary_Event **out);

BOUNDARY_MUST_USE snek_status boundary_Event_get_data(boundary_Event_ref self, boundary_Bytes_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Event_into_data(boundary_Event *self, boundary_Bytes **out);

BOUNDARY_MUST_USE snek_status boundary_Event_new_noted(boundary_Journal *journal, boundary_Signal signal, boundary_Event **out);

BOUNDARY_MUST_USE snek_status boundary_Event_get_noted_journal(boundary_Event_ref self, boundary_Journal_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Event_get_noted_signal(boundary_Event_ref self, boundary_option_Signal *out);

BOUNDARY_MUST_USE snek_status boundary_Event_into_noted(boundary_Event *self, boundary_Journal **out0, boundary_Signal *out1, bool *matched);

void boundary_Counter_free(boundary_Counter *self);

BOUNDARY_MUST_USE snek_status boundary_Counter_as_ref(const boundary_Counter *self, boundary_Counter_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Counter_add(boundary_Counter_ref self, uint32_t amount, uint32_t *out);

BOUNDARY_MUST_USE boundary_Counter *boundary_Counter_new(void);

void boundary_Reader_free(boundary_Reader *self);

BOUNDARY_MUST_USE snek_status boundary_Reader_as_ref(const boundary_Reader *self, boundary_Reader_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Reader_next(boundary_Reader *self, boundary_option_u8 *out);

BOUNDARY_MUST_USE snek_status boundary_Reader_rest(boundary_Reader_ref self, boundary_Bytes_ref *out);

void boundary_Vault_free(boundary_Vault *self);

BOUNDARY_MUST_USE snek_status boundary_Vault_as_ref(const boundary_Vault *self, boundary_Vault_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Vault_deposit(boundary_Vault_ref self, uint64_t amount, uint64_t *out);

BOUNDARY_MUST_USE boundary_Vault *boundary_Vault_new(void);

void boundary_Bag_free(boundary_Bag *self);

BOUNDARY_MUST_USE snek_status boundary_Bag_as_ref(const boundary_Bag *self, boundary_Bag_ref *out);

void boundary_Slip_free(boundary_Slip *self);

BOUNDARY_MUST_USE snek_status boundary_Slip_as_ref(const boundary_Slip *self, boundary_Slip_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Slip_debug(boundary_Slip_ref self, boundary_String **out);

BOUNDARY_MUST_USE snek_status boundary_Slip_which(boundary_Slip_ref self, boundary_Slip_Kind *out);

BOUNDARY_MUST_USE boundary_Slip *boundary_Slip_new_blank(void);

BOUNDARY_MUST_USE snek_status boundary_Slip_new_written(const boundary_Bytes *to, boundary_Stamp stamp, boundary_Slip **out);

BOUNDARY_MUST_USE snek_status boundary_Slip_get_written_to(boundary_Slip_ref self, boundary_Bytes_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Slip_get_written_stamp(boundary_Slip_ref self, boundary_option_Stamp *out);

BOUNDARY_MUST_USE snek_status boundary_Slip_clone(boundary_Slip_ref self, boundary_Slip **out);

void boundary_Drawer_free(boundary_Drawer *self);

BOUNDARY_MUST_USE snek_status boundary_Drawer_as_ref(const boundary_Drawer *self, boundary_Drawer_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Drawer_from_fields(boundary_String *label, boundary_Vec_u32 *pages, boundary_option_Sash sash, boundary_Drawer **out);

BOUNDARY_MUST_USE snek_status boundary_Drawer_get_label(boundary_Drawer_ref self, boundary_String_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Drawer_get_pages(boundary_Drawer_ref self, boundary_Vec_u32_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Drawer_get_sash(boundary_Drawer_ref self, boundary_option_Sash *out);

BOUNDARY_MUST_USE snek_status boundary_Drawer_into_fields(boundary_Drawer *self, boundary_String **out0, boundary_Vec_u32 **out1, boundary_option_Sash *out2);

void boundary_Shelf_free(boundary_Shelf *self);

BOUNDARY_MUST_USE snek_status boundary_Shelf_as_ref(const boundary_Shelf *self, boundary_Shelf_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Shelf_from_fields(boundary_Journal *journal, boundary_Column column, boundary_Shelf **out);

BOUNDARY_MUST_USE snek_status boundary_Shelf_get_journal(boundary_Shelf_ref self, boundary_Journal_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Shelf_get_column(boundary_Shelf_ref self, boundary_Column *out);

BOUNDARY_MUST_USE snek_status boundary_Shelf_into_fields(boundary_Shelf *self, boundary_Journal **out0, boundary_Column *out1);

void boundary_Message_free(boundary_Message *self);

BOUNDARY_MUST_USE snek_status boundary_Message_as_ref(const boundary_Message *self, boundary_Message_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Message_into_parts(boundary_Message *self, boundary_String **out0, boundary_Bytes **out1, boundary_Kind **out2);

BOUNDARY_MUST_USE snek_status boundary_Message_new(boundary_String_ref name, boundary_array_u8_4 key, boundary_Message **out);

BOUNDARY_MUST_USE snek_status boundary_Message_number(boundary_Message_ref self, uint64_t *out);

BOUNDARY_MUST_USE snek_status boundary_Message_push(boundary_Message *self, uint8_t byte);

BOUNDARY_MUST_USE snek_status boundary_Message_from_fields(boundary_String *name, boundary_array_u8_4 key, boundary_Bytes *body, boundary_Vec_Sample *samples, boundary_Kind *kind, boundary_option_tuple_u16_Column route, boundary_Message **out);

BOUNDARY_MUST_USE snek_status boundary_Message_get_name(boundary_Message_ref self, boundary_String_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Message_get_key(boundary_Message_ref self, boundary_array_u8_4 *out);

BOUNDARY_MUST_USE snek_status boundary_Message_get_body(boundary_Message_ref self, boundary_Bytes_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Message_get_samples(boundary_Message_ref self, boundary_Vec_Sample_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Message_get_kind(boundary_Message_ref self, boundary_Kind_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Message_get_route(boundary_Message_ref self, boundary_option_tuple_u16_Column *out);

BOUNDARY_MUST_USE snek_status boundary_Message_into_fields(boundary_Message *self, boundary_String **out0, boundary_array_u8_4 *out1, boundary_Bytes **out2, boundary_Vec_Sample **out3, boundary_Kind **out4, boundary_option_tuple_u16_Column *out5);

BOUNDARY_MUST_USE snek_status boundary_Message_clone(boundary_Message_ref self, boundary_Message **out);

void boundary_Kind_free(boundary_Kind *self);

BOUNDARY_MUST_USE snek_status boundary_Kind_as_ref(const boundary_Kind *self, boundary_Kind_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Kind_debug(boundary_Kind_ref self, boundary_String **out);

BOUNDARY_MUST_USE snek_status boundary_Kind_which(boundary_Kind_ref self, boundary_Kind_Kind *out);

BOUNDARY_MUST_USE boundary_Kind *boundary_Kind_new_plain(void);

BOUNDARY_MUST_USE snek_status boundary_Kind_new_tagged(boundary_String *value, boundary_Kind **out);

BOUNDARY_MUST_USE snek_status boundary_Kind_get_tagged(boundary_Kind_ref self, boundary_String_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Kind_into_tagged(boundary_Kind *self, boundary_String **out);

BOUNDARY_MUST_USE snek_status boundary_Kind_new_levels(boundary_Vec_u32 *levels, boundary_tuple_u8_bool pair, boundary_Kind **out);

BOUNDARY_MUST_USE snek_status boundary_Kind_get_levels_levels(boundary_Kind_ref self, boundary_Vec_u32_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Kind_get_levels_pair(boundary_Kind_ref self, boundary_option_tuple_u8_bool *out);

BOUNDARY_MUST_USE snek_status boundary_Kind_into_levels(boundary_Kind *self, boundary_Vec_u32 **out0, boundary_tuple_u8_bool *out1, bool *matched);

BOUNDARY_MUST_USE snek_status boundary_Kind_clone(boundary_Kind_ref self, boundary_Kind **out);

void boundary_Noisy_free(boundary_Noisy *self);

BOUNDARY_MUST_USE snek_status boundary_Noisy_as_ref(const boundary_Noisy *self, boundary_Noisy_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Noisy_amount(boundary_Noisy_ref self, uint64_t *out);

BOUNDARY_MUST_USE boundary_Noisy *boundary_Noisy_new(uint64_t amount);

void boundary_Vec_tuple_u16_bool_free(boundary_Vec_tuple_u16_bool *self);

BOUNDARY_MUST_USE snek_status boundary_Vec_tuple_u16_bool_as_ref(const boundary_Vec_tuple_u16_bool *self, boundary_Vec_tuple_u16_bool_ref *out);

BOUNDARY_MUST_USE boundary_Vec_tuple_u16_bool *boundary_Vec_tuple_u16_bool_new(size_t room);

BOUNDARY_MUST_USE snek_status boundary_Vec_tuple_u16_bool_push(boundary_Vec_tuple_u16_bool *self, boundary_tuple_u16_bool item);

BOUNDARY_MUST_USE snek_status boundary_Vec_tuple_u16_bool_pop(boundary_Vec_tuple_u16_bool *self, boundary_option_tuple_u16_bool *out);

BOUNDARY_MUST_USE snek_status boundary_Vec_tuple_u16_bool_get(boundary_Vec_tuple_u16_bool_ref self, size_t index, boundary_tuple_u16_bool *out);

BOUNDARY_MUST_USE snek_status boundary_Vec_tuple_u16_bool_clone(boundary_Vec_tuple_u16_bool_ref self, boundary_Vec_tuple_u16_bool **out);

BOUNDARY_MUST_USE snek_status boundary_Vec_tuple_u16_bool_eq(boundary_Vec_tuple_u16_bool_ref self, boundary_Vec_tuple_u16_bool_ref other, bool *out);

BOUNDARY_MUST_USE snek_status boundary_Vec_tuple_u16_bool_hash(boundary_Vec_tuple_u16_bool_ref self, uint64_t *out);

void boundary_Bytes_free(boundary_Bytes *self);

BOUNDARY_MUST_USE snek_status boundary_Bytes_as_ref(const boundary_Bytes *self, boundary_Bytes_ref *out);

static inline boundary_Bytes_ref boundary_Bytes_view(const uint8_t *ptr, size_t len);

BOUNDARY_MUST_USE snek_status boundary_Bytes_as_mut(boundary_Bytes *self, boundary_Bytes_mut *out);

static inline boundary_Bytes_mut boundary_Bytes_view_mut(uint8_t *ptr, size_t len);

BOUNDARY_MUST_USE boundary_Bytes *boundary_Bytes_zeroed(size_t len);

BOUNDARY_MUST_USE snek_status boundary_Bytes_clone(boundary_Bytes_ref self, boundary_Bytes **out);

BOUNDARY_MUST_USE snek_status boundary_Bytes_eq(boundary_Bytes_ref self, boundary_Bytes_ref other, bool *out);

BOUNDARY_MUST_USE snek_status boundary_Bytes_hash(boundary_Bytes_ref self, uint64_t *out);

void boundary_String_free(boundary_String *self);

BOUNDARY_MUST_USE snek_status boundary_String_as_ref(const boundary_String *self, boundary_String_ref *out);

BOUNDARY_MUST_USE bool boundary_String_view(const char *ptr, size_t len, boundary_String_ref *out);

BOUNDARY_MUST_USE snek_status boundary_String_clone(boundary_String_ref self, boundary_String **out);

BOUNDARY_MUST_USE snek_status boundary_String_eq(boundary_String_ref self, boundary_String_ref other, bool *out);

BOUNDARY_MUST_USE snek_status boundary_String_hash(boundary_String_ref self, uint64_t *out);

void boundary_Vec_u32_free(boundary_Vec_u32 *self);

BOUNDARY_MUST_USE snek_status boundary_Vec_u32_as_ref(const boundary_Vec_u32 *self, boundary_Vec_u32_ref *out);

static inline boundary_Vec_u32_ref boundary_Vec_u32_view(const uint32_t *ptr, size_t len);

BOUNDARY_MUST_USE boundary_Vec_u32 *boundary_Vec_u32_zeroed(size_t len);

BOUNDARY_MUST_USE snek_status boundary_Vec_u32_clone(boundary_Vec_u32_ref self, boundary_Vec_u32 **out);

BOUNDARY_MUST_USE snek_status boundary_Vec_u32_eq(boundary_Vec_u32_ref self, boundary_Vec_u32_ref other, bool *out);

BOUNDARY_MUST_USE snek_status boundary_Vec_u32_hash(boundary_Vec_u32_ref self, uint64_t *out);

void boundary_Vec_Sample_free(boundary_Vec_Sample *self);

BOUNDARY_MUST_USE snek_status boundary_Vec_Sample_as_ref(const boundary_Vec_Sample *self, boundary_Vec_Sample_ref *out);

BOUNDARY_MUST_USE boundary_Vec_Sample *boundary_Vec_Sample_new(size_t room);

BOUNDARY_MUST_USE snek_status boundary_Vec_Sample_push(boundary_Vec_Sample *self, boundary_Sample item);

BOUNDARY_MUST_USE snek_status boundary_Vec_Sample_pop(boundary_Vec_Sample *self, boundary_option_Sample *out);

BOUNDARY_MUST_USE snek_status boundary_Vec_Sample_get(boundary_Vec_Sample_ref self, size_t index, boundary_Sample *out);

BOUNDARY_MUST_USE snek_status boundary_Vec_Sample_clone(boundary_Vec_Sample_ref self, boundary_Vec_Sample **out);

void boundary_Vec_Acked_free(boundary_Vec_Acked *self);

BOUNDARY_MUST_USE snek_status boundary_Vec_Acked_as_ref(const boundary_Vec_Acked *self, boundary_Vec_Acked_ref *out);

BOUNDARY_MUST_USE boundary_Vec_Acked *boundary_Vec_Acked_new(size_t room);

BOUNDARY_MUST_USE snek_status boundary_Vec_Acked_push(boundary_Vec_Acked *self, boundary_Acked item);

BOUNDARY_MUST_USE snek_status boundary_Vec_Acked_pop(boundary_Vec_Acked *self, boundary_option_Acked *out);

BOUNDARY_MUST_USE snek_status boundary_Vec_Acked_get(boundary_Vec_Acked_ref self, size_t index, boundary_Acked *out);

BOUNDARY_MUST_USE snek_status boundary_Vec_Acked_clone(boundary_Vec_Acked_ref self, boundary_Vec_Acked **out);

BOUNDARY_MUST_USE snek_status boundary_Vec_Acked_eq(boundary_Vec_Acked_ref self, boundary_Vec_Acked_ref other, bool *out);

BOUNDARY_MUST_USE snek_status boundary_Vec_Acked_hash(boundary_Vec_Acked_ref self, uint64_t *out);

void boundary_Vec_Stamp_free(boundary_Vec_Stamp *self);

BOUNDARY_MUST_USE snek_status boundary_Vec_Stamp_as_ref(const boundary_Vec_Stamp *self, boundary_Vec_Stamp_ref *out);

BOUNDARY_MUST_USE boundary_Vec_Stamp *boundary_Vec_Stamp_new(size_t room);

BOUNDARY_MUST_USE snek_status boundary_Vec_Stamp_push(boundary_Vec_Stamp *self, boundary_Stamp item);

BOUNDARY_MUST_USE snek_status boundary_Vec_Stamp_pop(boundary_Vec_Stamp *self, boundary_option_Stamp *out);

BOUNDARY_MUST_USE snek_status boundary_Vec_Stamp_get(boundary_Vec_Stamp_ref self, size_t index, boundary_Stamp *out);

BOUNDARY_MUST_USE snek_status boundary_Vec_Stamp_clone(boundary_Vec_Stamp_ref self, boundary_Vec_Stamp **out);

BOUNDARY_MUST_USE snek_status boundary_Vec_Stamp_eq(boundary_Vec_Stamp_ref self, boundary_Vec_Stamp_ref other, bool *out);

BOUNDARY_MUST_USE snek_status boundary_Vec_Stamp_hash(boundary_Vec_Stamp_ref self, uint64_t *out);

void boundary_Vec_Shelf_free(boundary_Vec_Shelf *self);

BOUNDARY_MUST_USE snek_status boundary_Vec_Shelf_as_ref(const boundary_Vec_Shelf *self, boundary_Vec_Shelf_ref *out);

BOUNDARY_MUST_USE boundary_Vec_Shelf *boundary_Vec_Shelf_new(size_t room);

BOUNDARY_MUST_USE snek_status boundary_Vec_Shelf_push(boundary_Vec_Shelf *self, boundary_Shelf *item);

BOUNDARY_MUST_USE snek_status boundary_Vec_Shelf_pop(boundary_Vec_Shelf *self, boundary_Shelf **out);

BOUNDARY_MUST_USE snek_status boundary_Vec_Shelf_get(boundary_Vec_Shelf_ref self, size_t index, boundary_Shelf_ref *out);

void boundary_Vec_String_free(boundary_Vec_String *self);

BOUNDARY_MUST_USE snek_status boundary_Vec_String_as_ref(const boundary_Vec_String *self, boundary_Vec_String_ref *out);

BOUNDARY_MUST_USE boundary_Vec_String *boundary_Vec_String_new(size_t room);

BOUNDARY_MUST_USE snek_status boundary_Vec_String_push(boundary_Vec_String *self, boundary_String *item);

BOUNDARY_MUST_USE snek_status boundary_Vec_String_pop(boundary_Vec_String *self, boundary_String **out);

BOUNDARY_MUST_USE snek_status boundary_Vec_String_get(boundary_Vec_String_ref self, size_t index, boundary_String_ref *out);

BOUNDARY_MUST_USE snek_status boundary_Vec_String_clone(boundary_Vec_String_ref self, boundary_Vec_String **out);

BOUNDARY_MUST_USE snek_status boundary_Vec_String_eq(boundary_Vec_String_ref self, boundary_Vec_String_ref other, bool *out);

BOUNDARY_MUST_USE snek_status boundary_Vec_String_hash(boundary_Vec_String_ref self, uint64_t *out);

void boundary_Vec_Wide_free(boundary_Vec_Wide *self);

BOUNDARY_MUST_USE snek_status boundary_Vec_Wide_as_ref(const boundary_Vec_Wide *self, boundary_Vec_Wide_ref *out);

BOUNDARY_MUST_USE boundary_Vec_Wide *boundary_Vec_Wide_new(size_t room);

BOUNDARY_MUST_USE snek_status boundary_Vec_Wide_push(boundary_Vec_Wide *self, boundary_Wide item);

BOUNDARY_MUST_USE snek_status boundary_Vec_Wide_pop(boundary_Vec_Wide *self, boundary_option_Wide *out);

BOUNDARY_MUST_USE snek_status boundary_Vec_Wide_get(boundary_Vec_Wide_ref self, size_t index, boundary_Wide *out);

BOUNDARY_MUST_USE snek_status boundary_Vec_Wide_clone(boundary_Vec_Wide_ref self, boundary_Vec_Wide **out);

uint32_t boundary_Column_into_u32(boundary_Column self);

BOUNDARY_MUST_USE bool boundary_Column_try_from_u32(uint32_t value, boundary_Column *out);

boundary_option_Acked boundary_Acked_new(uint64_t packet, uint16_t size);

uint64_t boundary_Acked_packet(boundary_Acked self);

uint16_t boundary_Acked_size(boundary_Acked self);

bool boundary_Acked_eq(boundary_Acked self, boundary_Acked other);

uint64_t boundary_Acked_hash(boundary_Acked self);

bool boundary_Address_is_none(boundary_Address self);

boundary_Address boundary_Address_none(void);

BOUNDARY_MUST_USE boundary_String *boundary_Stamp_debug(boundary_Stamp self);

bool boundary_Stamp_eq(boundary_Stamp self, boundary_Stamp other);

uint64_t boundary_Stamp_hash(boundary_Stamp self);

boundary_Sample boundary_Sample_moved(boundary_Sample self, uint64_t by);

boundary_Sample boundary_Sample_new(uint64_t at, int16_t level);

void boundary_Sample_raise(boundary_Sample *self, int16_t by);

BOUNDARY_MUST_USE boundary_String *boundary_Sample_debug(boundary_Sample self);

void boundary_Wide_grow(boundary_Wide *self);

uint64_t boundary_Wide_low(boundary_Wide self);

BOUNDARY_MUST_USE boundary_String *boundary_Wide_debug(boundary_Wide self);

uint8_t boundary_Code_gap(boundary_Code self);

BOUNDARY_MUST_USE bool boundary_Code_try_from_array_u8_2(boundary_array_u8_2 value, boundary_Code *out, boundary_NoCode *err);

boundary_tuple_u8_u8 boundary_Code_into_tuple_u8_u8(boundary_Code self);

BOUNDARY_MUST_USE snek_status boundary_Code_try_from_bytes(boundary_Bytes_ref value, boundary_Code *out, boundary_NoCode *err, bool *matched);

size_t boundary_Signal_size(boundary_Signal self);

BOUNDARY_MUST_USE boundary_String *boundary_Refused_debug(boundary_Refused self);

BOUNDARY_MUST_USE boundary_String *boundary_Only_debug(boundary_Only self);

BOUNDARY_MUST_USE boundary_String *boundary_Fault_debug(boundary_Fault self);

bool boundary_Fault_eq(boundary_Fault self, boundary_Fault other);

uint64_t boundary_Fault_hash(boundary_Fault self);

BOUNDARY_MUST_USE boundary_String *boundary_NoCode_debug(boundary_NoCode self);

boundary_tuple_bool_bool boundary_asked(boundary_tuple_u16_bool first, boundary_tuple_u16_bool second, bool (*ask)(void *data, boundary_tuple_u16_bool), void *ask_data);

uint8_t boundary_mask(boundary_Column column);

uint64_t boundary_remaining(uint64_t now, uint64_t start, uint64_t timeout);

BOUNDARY_MUST_USE snek_status boundary_count_if(boundary_Bytes_ref bytes, bool (*test)(void *data, uint8_t), void *test_data, size_t *out);

uint64_t boundary_deposit(uint64_t amount);

BOUNDARY_MUST_USE snek_status boundary_first_digit(boundary_String_ref text, boundary_option_u32 *out);

BOUNDARY_MUST_USE snek_status boundary_reverse(boundary_Bytes_mut bytes);

BOUNDARY_MUST_USE snek_status boundary_operators(boundary_Bytes_ref bytes, uint64_t *out);

BOUNDARY_MUST_USE snek_status boundary_vectors(boundary_Bytes_ref bytes, uint64_t *out);

BOUNDARY_MUST_USE snek_status boundary_zoo(boundary_Bytes_ref bytes, uint64_t *out);

BOUNDARY_MUST_USE snek_status boundary_levels(boundary_Bytes_ref bytes, uint64_t *out);

uint32_t boundary_halvings(uint64_t number);

BOUNDARY_MUST_USE snek_status boundary_logged(boundary_Journal *log, boundary_Bytes_ref line, boundary_Vec_tuple_u16_bool *ports, size_t *out);

BOUNDARY_MUST_USE snek_status boundary_opened(boundary_Route *route, uint16_t least, boundary_Route **out, boundary_tuple_u16_bool *err, bool *matched);

BOUNDARY_MUST_USE snek_status boundary_count_cases(boundary_Bytes_ref bytes, uint64_t *out);

BOUNDARY_MUST_USE snek_status boundary_deposit_cases(boundary_Bytes_ref bytes, uint64_t *out);

BOUNDARY_MUST_USE snek_status boundary_digit_cases(boundary_Bytes_ref bytes, uint64_t *out);

BOUNDARY_MUST_USE snek_status boundary_mask_cases(boundary_Bytes_ref bytes, uint64_t *out);

BOUNDARY_MUST_USE snek_status boundary_remaining_cases(boundary_Bytes_ref bytes, uint64_t *out);

BOUNDARY_MUST_USE snek_status boundary_reverse_cases(boundary_Bytes_ref bytes, uint64_t *out);

BOUNDARY_MUST_USE snek_status boundary_after(boundary_Vec_Acked_ref acks, size_t count, boundary_Vec_Acked_ref *out);

BOUNDARY_MUST_USE snek_status boundary_crossing_cases(boundary_Bytes_ref bytes, uint64_t *out);

BOUNDARY_MUST_USE snek_status boundary_cut(boundary_Bytes *bytes, size_t at, boundary_Bytes **out);

BOUNDARY_MUST_USE snek_status boundary_decode(boundary_Bytes_ref bytes, boundary_Signal *out, boundary_Refused *err, bool *matched);

BOUNDARY_MUST_USE snek_status boundary_encode(boundary_Signal signal, boundary_Bytes *out_);

BOUNDARY_MUST_USE snek_status boundary_extended(boundary_Bytes *first, boundary_Bytes_ref second, boundary_Bytes **out);

BOUNDARY_MUST_USE snek_status boundary_halve(boundary_Vec_Acked *acks);

boundary_Only boundary_swapped(boundary_Only it);

BOUNDARY_MUST_USE snek_status boundary_turned(boundary_Event *event, boundary_Event **out);

BOUNDARY_MUST_USE snek_status boundary_unused(boundary_Vec_Acked_ref acks, uint64_t *out);

BOUNDARY_MUST_USE snek_status boundary_weight(boundary_Event *event, uint64_t *out);

BOUNDARY_MUST_USE snek_status boundary_direct_cases(boundary_Bytes_ref bytes, uint64_t *out);

BOUNDARY_MUST_USE snek_status boundary_hash(boundary_Bytes_ref bytes, uint64_t *out);

BOUNDARY_MUST_USE snek_status boundary_joined(boundary_Journal *first, boundary_Journal_ref second, boundary_Journal **out);

BOUNDARY_MUST_USE snek_status boundary_owned_cases(boundary_Bytes_ref bytes, uint64_t *out);

BOUNDARY_MUST_USE boundary_Bag *boundary_bag(void);

BOUNDARY_MUST_USE snek_status boundary_last(boundary_Bag_ref bag, boundary_Bytes_ref *out);

BOUNDARY_MUST_USE snek_status boundary_latest(boundary_Vec_Stamp_ref stamps, uint32_t *out, boundary_Fault *err, bool *matched);

boundary_Stamp boundary_paid(boundary_Stamp stamp, uint32_t days);

BOUNDARY_MUST_USE snek_status boundary_parcels_cases(boundary_Bytes_ref bytes, uint64_t *out);

uint16_t boundary_price(boundary_Weight weight);

BOUNDARY_MUST_USE snek_status boundary_put(boundary_Bag *bag, boundary_Bytes_ref thing, size_t *out);

BOUNDARY_MUST_USE snek_status boundary_slip(const boundary_Bytes *bytes, boundary_Slip **out);

BOUNDARY_MUST_USE snek_status boundary_slip_number(boundary_Slip *slip, uint64_t *out);

BOUNDARY_MUST_USE bool boundary_weighed(uint16_t grams, boundary_Weight *out, boundary_Fault *err);

BOUNDARY_MUST_USE snek_status boundary_drawer_number(boundary_Drawer_ref it, uint64_t *out);

uint64_t boundary_sash_number(boundary_Sash it);

uint64_t boundary_sole_number(boundary_Sole it);

BOUNDARY_MUST_USE snek_status boundary_add_sample(boundary_Vec_Sample *samples, boundary_Sample sample);

BOUNDARY_MUST_USE snek_status boundary_chosen(boundary_Vec_Sample *samples, boundary_option_Sample (*choose)(void *data, boundary_Sample, boundary_tuple_u8_array_u8_2), void *choose_data, boundary_Vec_Sample **out);

BOUNDARY_MUST_USE snek_status boundary_coded(boundary_Bytes_ref bytes, boundary_array_u8_4 key, size_t room, uint32_t *out0, boundary_Bytes **out1, boundary_result_usize_usize *out2);

BOUNDARY_MUST_USE snek_status boundary_last_shelf(boundary_Vec_Shelf *shelves, boundary_Shelf **out);

BOUNDARY_MUST_USE snek_status boundary_piped(boundary_Bytes_ref bytes, boundary_Bytes *(*pipe)(void *data, boundary_Bytes *), void *pipe_data, boundary_Bytes **out);

BOUNDARY_MUST_USE snek_status boundary_repeat(boundary_String *text);

BOUNDARY_MUST_USE snek_status boundary_samples_number(boundary_Vec_Sample_ref samples, uint64_t *out);

boundary_Scale boundary_scaled(boundary_Scale it);

BOUNDARY_MUST_USE snek_status boundary_sent(boundary_Message *message, bool (*send)(void *data, boundary_Message *, boundary_Column, boundary_Message **, boundary_String **), void *send_data, boundary_Message **out);

BOUNDARY_MUST_USE snek_status boundary_sentence(boundary_Vec_String *words, boundary_String **out);

BOUNDARY_MUST_USE snek_status boundary_shelves(boundary_Bytes_ref bytes, boundary_Vec_Shelf **out);

BOUNDARY_MUST_USE snek_status boundary_turn(boundary_Kind *kind);

BOUNDARY_MUST_USE snek_status boundary_values_cases(boundary_Bytes_ref bytes, uint64_t *out);

BOUNDARY_MUST_USE snek_status boundary_widest(boundary_Vec_Wide *all, boundary_option_Wide *out);

BOUNDARY_MUST_USE snek_status boundary_words(boundary_String_ref text, boundary_Vec_String **out);
