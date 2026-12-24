uint32_t boundary_std_abi(void);

const char *boundary_status_message(snek_status status);

const char *boundary_status_holder(void);

void boundary_buf_free(snek_buf buf);

BOUNDARY_MUST_USE snek_buf boundary_buf_copy(snek_buf view);

BOUNDARY_MUST_USE snek_buf boundary_buf_clone(snek_buf buf);

BOUNDARY_MUST_USE snek_buf boundary_ref_bytes(snek_bytes_ref borrowed, snek_status *status);

BOUNDARY_MUST_USE snek_bytes_ref boundary_buf_as_ref(snek_buf buf);

BOUNDARY_MUST_USE snek_str_ref boundary_str_as_ref(snek_buf buf);

void boundary_thread_wake(snek_wake wake);

void boundary_thread_drain(void);

typedef struct boundary_Journal boundary_Journal;

typedef struct boundary_Journal_ref { snek_ref raw; } boundary_Journal_ref;

typedef struct boundary_Journal_mut { boundary_Journal_ref shared; } boundary_Journal_mut;

typedef struct boundary_Acked boundary_Acked;

typedef struct boundary_Part boundary_Part;

typedef struct boundary_Event boundary_Event;

typedef struct boundary_Event_ref { snek_ref raw; } boundary_Event_ref;

typedef struct boundary_Event_mut { boundary_Event_ref shared; } boundary_Event_mut;

typedef struct boundary_Address boundary_Address;

typedef struct boundary_Counter boundary_Counter;

typedef struct boundary_Counter_ref { snek_ref raw; } boundary_Counter_ref;

typedef struct boundary_Counter_mut { boundary_Counter_ref shared; } boundary_Counter_mut;

typedef struct boundary_Reader boundary_Reader;

typedef struct boundary_Loan boundary_Loan;

typedef struct boundary_Loan_ref { snek_ref raw; } boundary_Loan_ref;

typedef struct boundary_Loan_mut { boundary_Loan_ref shared; } boundary_Loan_mut;

typedef struct boundary_Shared boundary_Shared;

typedef struct boundary_Shared_ref { snek_ref raw; } boundary_Shared_ref;

typedef struct boundary_Shared_mut { boundary_Shared_ref shared; } boundary_Shared_mut;

typedef struct boundary_Vault boundary_Vault;

typedef struct boundary_Vault_ref { snek_ref raw; } boundary_Vault_ref;

typedef struct boundary_Vault_mut { boundary_Vault_ref shared; } boundary_Vault_mut;

typedef struct boundary_Bag boundary_Bag;

typedef struct boundary_Bag_ref { snek_ref raw; } boundary_Bag_ref;

typedef struct boundary_Bag_mut { boundary_Bag_ref shared; } boundary_Bag_mut;

typedef struct boundary_Slip boundary_Slip;

typedef struct boundary_Shelf boundary_Shelf;

typedef struct boundary_Shelf_ref { snek_ref raw; } boundary_Shelf_ref;

typedef struct boundary_Shelf_mut { boundary_Shelf_ref shared; } boundary_Shelf_mut;

typedef struct boundary_Noisy boundary_Noisy;

typedef struct boundary_Noisy_ref { snek_ref raw; } boundary_Noisy_ref;

typedef struct boundary_Noisy_mut { boundary_Noisy_ref shared; } boundary_Noisy_mut;

typedef enum boundary_Refused {
	BOUNDARY_REFUSED_SHORT = 3,
	BOUNDARY_REFUSED_UNKNOWN = 7,
} boundary_Refused;

typedef enum boundary_Fault {
	BOUNDARY_FAULT_UNPAID = 2,
	BOUNDARY_FAULT_HEAVY = 5,
} boundary_Fault;

typedef struct boundary_vec_Acked {
	boundary_Acked *const *ptr;
	size_t len;
	void *owner;
} boundary_vec_Acked;

void boundary_vec_Acked_free(boundary_vec_Acked vec);

typedef struct boundary_Sample {
	bool is_last;
	uint64_t at;
	int16_t level;
} boundary_Sample;

typedef struct boundary_vec_Sample {
	const boundary_Sample *ptr;
	size_t len;
	void *owner;
} boundary_vec_Sample;

void boundary_vec_Sample_free(boundary_vec_Sample vec);

typedef struct boundary_vec_Shelf {
	boundary_Shelf *const *ptr;
	size_t len;
	void *owner;
} boundary_vec_Shelf;

void boundary_vec_Shelf_free(boundary_vec_Shelf vec);

typedef struct boundary_Stamp {
	bool is_paid;
	uint32_t day;
} boundary_Stamp;

typedef struct boundary_vec_Stamp {
	const boundary_Stamp *ptr;
	size_t len;
	void *owner;
} boundary_vec_Stamp;

void boundary_vec_Stamp_free(boundary_vec_Stamp vec);

typedef struct boundary_Wide {
	uint8_t small;
	snek_u128 number;
} boundary_Wide;

typedef struct boundary_vec_Wide {
	const boundary_Wide *ptr;
	size_t len;
	void *owner;
} boundary_vec_Wide;

void boundary_vec_Wide_free(boundary_vec_Wide vec);

typedef struct boundary_vec_string {
	const snek_buf *ptr;
	size_t len;
	void *owner;
} boundary_vec_string;

void boundary_vec_string_free(boundary_vec_string vec);

typedef struct boundary_tuple_u16_bool {
	uint16_t _0;
	bool _1;
} boundary_tuple_u16_bool;

typedef struct boundary_vec_tuple_u16_bool {
	const boundary_tuple_u16_bool *ptr;
	size_t len;
	void *owner;
} boundary_vec_tuple_u16_bool;

void boundary_vec_tuple_u16_bool_free(boundary_vec_tuple_u16_bool vec);

typedef struct boundary_vec_u16 {
	const uint16_t *ptr;
	size_t len;
	void *owner;
} boundary_vec_u16;

void boundary_vec_u16_free(boundary_vec_u16 vec);

typedef struct boundary_vec_u32 {
	const uint32_t *ptr;
	size_t len;
	void *owner;
} boundary_vec_u32;

void boundary_vec_u32_free(boundary_vec_u32 vec);

typedef struct boundary_array_u8_2 {
	uint8_t items[2];
} boundary_array_u8_2;

typedef struct boundary_array_u8_4 {
	uint8_t items[4];
} boundary_array_u8_4;

typedef struct boundary_Column {
	uint32_t opaque[1];
} boundary_Column;

typedef struct boundary_option_Column {
	bool some;
	boundary_Column value;
} boundary_option_Column;

typedef struct boundary_option_Sample {
	bool some;
	boundary_Sample value;
} boundary_option_Sample;

typedef struct boundary_option_Wide {
	bool some;
	boundary_Wide value;
} boundary_option_Wide;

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

typedef enum boundary_Signal_tag {
	BOUNDARY_SIGNAL_IDLE = 0,
	BOUNDARY_SIGNAL_LEVEL = 1,
	BOUNDARY_SIGNAL_SPAN = 2,
	BOUNDARY_SIGNAL_AT = 3,
	BOUNDARY_SIGNAL_NEAR = 4,
	BOUNDARY_SIGNAL_WIDE = 5,
} boundary_Signal_tag;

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

typedef struct boundary_tuple_Journal_Signal {
	boundary_Journal *_0;
	boundary_Signal _1;
} boundary_tuple_Journal_Signal;

typedef struct boundary_option_tuple_Journal_Signal {
	bool some;
	boundary_tuple_Journal_Signal value;
} boundary_option_tuple_Journal_Signal;

typedef struct boundary_tuple_bytes_Stamp {
	snek_buf _0;
	boundary_Stamp _1;
} boundary_tuple_bytes_Stamp;

typedef struct boundary_option_tuple_bytes_Stamp {
	bool some;
	boundary_tuple_bytes_Stamp value;
} boundary_option_tuple_bytes_Stamp;

typedef struct boundary_tuple_u16_Column {
	uint16_t _0;
	boundary_Column _1;
} boundary_tuple_u16_Column;

typedef struct boundary_option_tuple_u16_Column {
	bool some;
	boundary_tuple_u16_Column value;
} boundary_option_tuple_u16_Column;

typedef struct boundary_option_u32 {
	bool some;
	uint32_t value;
} boundary_option_u32;

typedef struct boundary_option_u8 {
	bool some;
	uint8_t value;
} boundary_option_u8;

typedef struct boundary_tuple_u8_array_u8_2 {
	uint8_t _0;
	boundary_array_u8_2 _1;
} boundary_tuple_u8_array_u8_2;

typedef struct boundary_tuple_u8_bool {
	uint8_t _0;
	bool _1;
} boundary_tuple_u8_bool;

typedef struct boundary_result_usize_usize {
	bool ok;
	size_t value;
	size_t error;
} boundary_result_usize_usize;

typedef struct boundary_Route {
	boundary_tuple_u16_bool port;
	boundary_vec_tuple_u16_bool others;
	boundary_Sample sample;
} boundary_Route;

typedef struct boundary_Weight {
	uint16_t opaque[1];
} boundary_Weight;

typedef struct boundary_Scale {
	uint8_t _0;
	float _1;
	boundary_vec_u16 _2;
} boundary_Scale;

typedef struct boundary_Kind_Tagged {
	snek_buf _0;
} boundary_Kind_Tagged;

typedef struct boundary_Kind_Levels {
	boundary_vec_u32 levels;
	boundary_tuple_u8_bool pair;
} boundary_Kind_Levels;

typedef enum boundary_Kind_tag {
	BOUNDARY_KIND_PLAIN = 0,
	BOUNDARY_KIND_TAGGED = 1,
	BOUNDARY_KIND_LEVELS = 2,
} boundary_Kind_tag;

typedef struct boundary_Kind {
	boundary_Kind_tag tag;
	union {
		boundary_Kind_Tagged tagged;
		boundary_Kind_Levels levels;
	};
} boundary_Kind;

typedef struct boundary_Message {
	snek_buf name;
	boundary_array_u8_4 key;
	snek_buf body;
	boundary_vec_Sample samples;
	boundary_Kind kind;
	boundary_option_tuple_u16_Column route;
} boundary_Message;

typedef struct boundary_Code {
	uint8_t opaque[2];
} boundary_Code;

typedef struct boundary_Only_Pair {
	uint8_t _0;
	uint32_t _1;
} boundary_Only_Pair;

typedef enum boundary_Only_tag {
	BOUNDARY_ONLY_PAIR = 0,
} boundary_Only_tag;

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

typedef enum boundary_NoCode_tag {
	BOUNDARY_NOCODE_LENGTH = 0,
	BOUNDARY_NOCODE_ORDER = 1,
} boundary_NoCode_tag;

typedef struct boundary_NoCode {
	boundary_NoCode_tag tag;
	union {
		boundary_NoCode_Length length;
		boundary_NoCode_Order order;
	};
} boundary_NoCode;

typedef struct boundary_option_Sample_slot boundary_option_Sample_slot;

void boundary_option_Sample_slot_set(boundary_option_Sample_slot *slot, boundary_option_Sample value);

typedef struct boundary_result_Message_string_slot boundary_result_Message_string_slot;

void boundary_result_Message_string_slot_set(boundary_result_Message_string_slot *slot, boundary_Message value);

void boundary_result_Message_string_slot_fail(boundary_result_Message_string_slot *slot, snek_buf error);

void boundary_Journal_free(boundary_Journal *self);

void boundary_Journal_drop(boundary_Journal *self, snek_status *status);

static inline boundary_Journal_ref boundary_Journal_as_ref(const boundary_Journal *self);

static inline boundary_Journal_mut boundary_Journal_as_mut(boundary_Journal *self);

void boundary_Journal_append(boundary_Journal *self, boundary_Journal *other, snek_status *status);

void boundary_Journal_append_ref(boundary_Journal_mut self, boundary_Journal *other, snek_status *status);

BOUNDARY_MUST_USE snek_buf boundary_Journal_bytes(const boundary_Journal *self, snek_status *status);

snek_bytes_ref boundary_Journal_bytes_ref(boundary_Journal_ref self, snek_status *status);

BOUNDARY_MUST_USE snek_buf boundary_Journal_bytes_mut(boundary_Journal *self, snek_status *status);

snek_bytes_mut boundary_Journal_bytes_mut_ref(boundary_Journal_mut self, snek_status *status);

uint64_t boundary_Journal_finish(boundary_Journal *self, snek_status *status);

BOUNDARY_MUST_USE boundary_Journal *boundary_Journal_new(void);

void boundary_Journal_push(boundary_Journal *self, uint8_t byte, snek_status *status);

void boundary_Journal_push_ref(boundary_Journal_mut self, uint8_t byte, snek_status *status);

BOUNDARY_MUST_USE boundary_Reader *boundary_Journal_reader(const boundary_Journal *self, snek_status *status);

BOUNDARY_MUST_USE boundary_Journal *boundary_Journal_take(boundary_Journal *self, snek_status *status);

BOUNDARY_MUST_USE boundary_Journal *boundary_Journal_take_ref(boundary_Journal_mut self, snek_status *status);

void boundary_Acked_free(boundary_Acked *self);

BOUNDARY_MUST_USE boundary_Acked *boundary_Acked_clone(const boundary_Acked *self, snek_status *status);

BOUNDARY_MUST_USE boundary_Acked *boundary_Acked_new(uint64_t packet, uint16_t size);

uint64_t boundary_Acked_packet(const boundary_Acked *self, snek_status *status);

uint16_t boundary_Acked_size(const boundary_Acked *self, snek_status *status);

void boundary_Part_free(boundary_Part *self);

void boundary_Part_drop(boundary_Part *self, snek_status *status);

BOUNDARY_MUST_USE boundary_Part *boundary_Part_clone(const boundary_Part *self, snek_status *status);

uint32_t boundary_Part_which(const boundary_Part *self, snek_status *status);

BOUNDARY_MUST_USE boundary_Part *boundary_Part_new_bytes(snek_buf value);

BOUNDARY_MUST_USE snek_buf boundary_Part_into_bytes(const boundary_Part *self, snek_status *status);

BOUNDARY_MUST_USE boundary_Part *boundary_Part_new_text(snek_buf value);

BOUNDARY_MUST_USE snek_buf boundary_Part_into_text(const boundary_Part *self, snek_status *status);

BOUNDARY_MUST_USE boundary_Part *boundary_Part_new_acks(boundary_vec_Acked acks, snek_status *status);

BOUNDARY_MUST_USE boundary_vec_Acked boundary_Part_into_acks(const boundary_Part *self, snek_status *status);

void boundary_Event_free(boundary_Event *self);

void boundary_Event_drop(boundary_Event *self, snek_status *status);

static inline boundary_Event_ref boundary_Event_as_ref(const boundary_Event *self);

static inline boundary_Event_mut boundary_Event_as_mut(boundary_Event *self);

uint32_t boundary_Event_which(const boundary_Event *self, snek_status *status);

uint32_t boundary_Event_which_ref(boundary_Event_ref self, snek_status *status);

BOUNDARY_MUST_USE boundary_Event *boundary_Event_new_closed(void);

BOUNDARY_MUST_USE boundary_Event *boundary_Event_new_data(snek_buf value);

BOUNDARY_MUST_USE snek_buf boundary_Event_into_data(boundary_Event *self, snek_status *status);

BOUNDARY_MUST_USE boundary_Event *boundary_Event_new_noted(boundary_Journal *journal, boundary_Signal signal, snek_status *status);

BOUNDARY_MUST_USE boundary_option_tuple_Journal_Signal boundary_Event_into_noted(boundary_Event *self, snek_status *status);

void boundary_Address_free(boundary_Address *self);

void boundary_Address_drop(boundary_Address *self, snek_status *status);

BOUNDARY_MUST_USE boundary_Address *boundary_Address_clone(const boundary_Address *self, snek_status *status);

bool boundary_Address_is_none(const boundary_Address *self, snek_status *status);

BOUNDARY_MUST_USE boundary_Address *boundary_Address_none(void);

void boundary_Counter_free(boundary_Counter *self);

void boundary_Counter_drop(boundary_Counter *self, snek_status *status);

static inline boundary_Counter_ref boundary_Counter_as_ref(const boundary_Counter *self);

static inline boundary_Counter_mut boundary_Counter_as_mut(boundary_Counter *self);

uint32_t boundary_Counter_add(const boundary_Counter *self, uint32_t amount, snek_status *status);

uint32_t boundary_Counter_add_ref(boundary_Counter_ref self, uint32_t amount, snek_status *status);

BOUNDARY_MUST_USE boundary_Counter *boundary_Counter_new(void);

void boundary_Reader_free(boundary_Reader *self);

void boundary_Reader_drop(boundary_Reader *self, snek_status *status);

boundary_option_u8 boundary_Reader_next(boundary_Reader *self, snek_status *status);

BOUNDARY_MUST_USE snek_buf boundary_Reader_rest(const boundary_Reader *self, snek_status *status);

void boundary_Loan_free(boundary_Loan *self);

void boundary_Loan_drop(boundary_Loan *self, snek_status *status);

static inline boundary_Loan_ref boundary_Loan_as_ref(const boundary_Loan *self);

static inline boundary_Loan_mut boundary_Loan_as_mut(boundary_Loan *self);

BOUNDARY_MUST_USE boundary_Loan *boundary_Loan_new(uint64_t amount, snek_buf notes);

BOUNDARY_MUST_USE boundary_Loan *boundary_Loan_new_homed(uint64_t amount, snek_buf notes);

BOUNDARY_MUST_USE boundary_Loan *boundary_Loan_new_ref(uint64_t amount, snek_bytes_arg notes, snek_status *status);

BOUNDARY_MUST_USE boundary_Loan *boundary_Loan_new_ref_homed(uint64_t amount, snek_bytes_arg notes, snek_status *status);

BOUNDARY_MUST_USE snek_buf boundary_Loan_notes(const boundary_Loan *self, snek_status *status);

snek_bytes_ref boundary_Loan_notes_ref(boundary_Loan_ref self, snek_status *status);

snek_bytes_ref boundary_Loan_notes_ref_homed(boundary_Loan_ref self, snek_status *status);

void boundary_Shared_free(boundary_Shared *self);

void boundary_Shared_drop(boundary_Shared *self, snek_status *status);

static inline boundary_Shared_ref boundary_Shared_as_ref(const boundary_Shared *self);

static inline boundary_Shared_mut boundary_Shared_as_mut(boundary_Shared *self);

uint32_t boundary_Shared_add(const boundary_Shared *self, uint32_t amount, snek_status *status);

uint32_t boundary_Shared_add_ref(boundary_Shared_ref self, uint32_t amount, snek_status *status);

uint32_t boundary_Shared_add_ref_homed(boundary_Shared_ref self, uint32_t amount, snek_status *status);

BOUNDARY_MUST_USE boundary_Shared *boundary_Shared_again(const boundary_Shared *self, snek_status *status);

BOUNDARY_MUST_USE boundary_Shared *boundary_Shared_again_ref(boundary_Shared_ref self, snek_status *status);

BOUNDARY_MUST_USE boundary_Shared *boundary_Shared_again_ref_homed(boundary_Shared_ref self, snek_status *status);

BOUNDARY_MUST_USE boundary_Shared *boundary_Shared_new(void);

BOUNDARY_MUST_USE boundary_Shared *boundary_Shared_new_homed(void);

void boundary_Vault_free(boundary_Vault *self);

static inline boundary_Vault_ref boundary_Vault_as_ref(const boundary_Vault *self);

static inline boundary_Vault_mut boundary_Vault_as_mut(boundary_Vault *self);

uint64_t boundary_Vault_deposit(const boundary_Vault *self, uint64_t amount, snek_status *status);

uint64_t boundary_Vault_deposit_ref(boundary_Vault_ref self, uint64_t amount, snek_status *status);

BOUNDARY_MUST_USE boundary_Vault *boundary_Vault_new(void);

void boundary_Bag_free(boundary_Bag *self);

void boundary_Bag_drop(boundary_Bag *self, snek_status *status);

static inline boundary_Bag_ref boundary_Bag_as_ref(const boundary_Bag *self);

static inline boundary_Bag_mut boundary_Bag_as_mut(boundary_Bag *self);

void boundary_Slip_free(boundary_Slip *self);

void boundary_Slip_drop(boundary_Slip *self, snek_status *status);

BOUNDARY_MUST_USE boundary_Slip *boundary_Slip_clone(const boundary_Slip *self, snek_status *status);

bool boundary_Slip_eq(const boundary_Slip *a, const boundary_Slip *b, snek_status *status);

BOUNDARY_MUST_USE snek_buf boundary_Slip_debug(const boundary_Slip *self, snek_status *status);

uint32_t boundary_Slip_which(const boundary_Slip *self, snek_status *status);

BOUNDARY_MUST_USE boundary_Slip *boundary_Slip_new_blank(void);

BOUNDARY_MUST_USE boundary_Slip *boundary_Slip_new_written(snek_buf to, boundary_Stamp stamp);

BOUNDARY_MUST_USE boundary_option_tuple_bytes_Stamp boundary_Slip_into_written(const boundary_Slip *self, snek_status *status);

void boundary_Shelf_free(boundary_Shelf *self);

void boundary_Shelf_drop(boundary_Shelf *self, snek_status *status);

static inline boundary_Shelf_ref boundary_Shelf_as_ref(const boundary_Shelf *self);

static inline boundary_Shelf_mut boundary_Shelf_as_mut(boundary_Shelf *self);

boundary_Journal_mut boundary_Shelf_note_ref(boundary_Shelf_mut self, uint8_t byte, snek_status *status);

BOUNDARY_MUST_USE boundary_Shelf *boundary_Shelf_from_parts(boundary_Journal *journal, boundary_Column column, snek_status *status);

void boundary_Shelf_into_parts(boundary_Shelf *self, boundary_Journal **out0, boundary_Column *out1, snek_status *status);

void boundary_Noisy_free(boundary_Noisy *self);

static inline boundary_Noisy_ref boundary_Noisy_as_ref(const boundary_Noisy *self);

static inline boundary_Noisy_mut boundary_Noisy_as_mut(boundary_Noisy *self);

uint64_t boundary_Noisy_amount(const boundary_Noisy *self, snek_status *status);

uint64_t boundary_Noisy_amount_ref(boundary_Noisy_ref self, snek_status *status);

BOUNDARY_MUST_USE boundary_Noisy *boundary_Noisy_new(uint64_t amount);

BOUNDARY_MUST_USE bool boundary_Column_try_from_u32(uint32_t value, boundary_Column *out);

uint32_t boundary_Column_into_u32(const boundary_Column *self);

void boundary_Route_free(boundary_Route *self);

bool boundary_Route_eq(const boundary_Route *a, const boundary_Route *b);

BOUNDARY_MUST_USE snek_buf boundary_Route_debug(const boundary_Route *self);

bool boundary_Stamp_eq(const boundary_Stamp *a, const boundary_Stamp *b);

BOUNDARY_MUST_USE snek_buf boundary_Stamp_debug(const boundary_Stamp *self);

bool boundary_Sample_eq(const boundary_Sample *a, const boundary_Sample *b);

BOUNDARY_MUST_USE snek_buf boundary_Sample_debug(const boundary_Sample *self);

boundary_Sample boundary_Sample_moved(const boundary_Sample *self, uint64_t by);

boundary_Sample boundary_Sample_new(uint64_t at, int16_t level);

void boundary_Sample_raise(boundary_Sample *self, int16_t by);

void boundary_Scale_free(boundary_Scale *self);

bool boundary_Scale_eq(const boundary_Scale *a, const boundary_Scale *b);

BOUNDARY_MUST_USE snek_buf boundary_Scale_debug(const boundary_Scale *self);

void boundary_Message_free(boundary_Message *self);

void boundary_Message_into_parts(const boundary_Message *self, snek_buf *out0, snek_buf *out1, boundary_Kind *out2);

BOUNDARY_MUST_USE boundary_Message boundary_Message_new(snek_buf name, boundary_array_u8_4 key);

BOUNDARY_MUST_USE boundary_Message boundary_Message_new_ref(snek_str_arg name, boundary_array_u8_4 key, snek_status *status);

uint64_t boundary_Message_number(const boundary_Message *self);

void boundary_Message_push(boundary_Message *self, uint8_t byte);

bool boundary_Wide_eq(const boundary_Wide *a, const boundary_Wide *b);

BOUNDARY_MUST_USE snek_buf boundary_Wide_debug(const boundary_Wide *self);

void boundary_Wide_grow(boundary_Wide *self);

uint64_t boundary_Wide_low(const boundary_Wide *self);

uint8_t boundary_Code_gap(const boundary_Code *self);

BOUNDARY_MUST_USE bool boundary_Code_try_from_array_u8_2(boundary_array_u8_2 value, boundary_Code *out, boundary_NoCode *err);

BOUNDARY_MUST_USE bool boundary_Code_try_from_bytes(snek_buf value, boundary_Code *out, boundary_NoCode *err);

BOUNDARY_MUST_USE bool boundary_Code_try_from_bytes_ref(snek_bytes_arg value, boundary_Code *out, boundary_NoCode *err, snek_status *status);

void boundary_Code_into_tuple_u8_u8(const boundary_Code *self, uint8_t *out0, uint8_t *out1);

size_t boundary_Signal_size(const boundary_Signal *self);

bool boundary_Refused_eq(const boundary_Refused *a, const boundary_Refused *b);

BOUNDARY_MUST_USE snek_buf boundary_Refused_debug(const boundary_Refused *self);

bool boundary_Only_eq(const boundary_Only *a, const boundary_Only *b);

BOUNDARY_MUST_USE snek_buf boundary_Only_debug(const boundary_Only *self);

bool boundary_Fault_eq(const boundary_Fault *a, const boundary_Fault *b);

BOUNDARY_MUST_USE snek_buf boundary_Fault_debug(const boundary_Fault *self);

void boundary_Kind_free(boundary_Kind *self);

bool boundary_Kind_eq(const boundary_Kind *a, const boundary_Kind *b);

BOUNDARY_MUST_USE snek_buf boundary_Kind_debug(const boundary_Kind *self);

bool boundary_NoCode_eq(const boundary_NoCode *a, const boundary_NoCode *b);

BOUNDARY_MUST_USE snek_buf boundary_NoCode_debug(const boundary_NoCode *self);

uint8_t boundary_mask(boundary_Column column);

uint64_t boundary_remaining(uint64_t now, uint64_t start, uint64_t timeout);

size_t boundary_count_if(snek_buf bytes, bool (*test)(void *data, uint8_t), void *test_data);

size_t boundary_count_if_ref(snek_bytes_arg bytes, bool (*test)(void *data, uint8_t), void *test_data, snek_status *status);

uint64_t boundary_deposit(uint64_t amount);

boundary_option_u32 boundary_first_digit(snek_buf text);

boundary_option_u32 boundary_first_digit_ref(snek_str_arg text, snek_status *status);

void boundary_reverse(snek_buf bytes, snek_buf *bytes_out);

uint64_t boundary_operators(snek_buf bytes);

uint64_t boundary_operators_ref(snek_bytes_arg bytes, snek_status *status);

uint64_t boundary_vectors(snek_buf bytes);

uint64_t boundary_vectors_ref(snek_bytes_arg bytes, snek_status *status);

uint64_t boundary_zoo(snek_buf bytes);

uint64_t boundary_zoo_ref(snek_bytes_arg bytes, snek_status *status);

uint64_t boundary_levels(snek_buf bytes);

uint64_t boundary_levels_ref(snek_bytes_arg bytes, snek_status *status);

uint32_t boundary_halvings(uint64_t number);

size_t boundary_logged(boundary_Journal *log, snek_buf line, boundary_vec_tuple_u16_bool ports, snek_status *status);

size_t boundary_logged_ref(boundary_Journal_mut log, snek_bytes_arg line, boundary_vec_tuple_u16_bool ports, snek_status *status);

BOUNDARY_MUST_USE snek_buf boundary_longest(snek_buf first, snek_buf second);

snek_bytes_ref boundary_longest_ref(snek_bytes_ref first, snek_bytes_ref second, snek_status *status);

BOUNDARY_MUST_USE bool boundary_opened(boundary_Route route, uint16_t least, boundary_Route *out, boundary_tuple_u16_bool *err);

uint64_t boundary_count_cases(snek_buf bytes);

uint64_t boundary_count_cases_ref(snek_bytes_arg bytes, snek_status *status);

uint64_t boundary_deposit_cases(snek_buf bytes);

uint64_t boundary_deposit_cases_ref(snek_bytes_arg bytes, snek_status *status);

uint64_t boundary_digit_cases(snek_buf bytes);

uint64_t boundary_digit_cases_ref(snek_bytes_arg bytes, snek_status *status);

uint64_t boundary_mask_cases(snek_buf bytes);

uint64_t boundary_mask_cases_ref(snek_bytes_arg bytes, snek_status *status);

uint64_t boundary_remaining_cases(snek_buf bytes);

uint64_t boundary_remaining_cases_ref(snek_bytes_arg bytes, snek_status *status);

uint64_t boundary_reverse_cases(snek_buf bytes);

uint64_t boundary_reverse_cases_ref(snek_bytes_arg bytes, snek_status *status);

BOUNDARY_MUST_USE boundary_vec_Acked boundary_after(boundary_vec_Acked acks, size_t count, snek_status *status);

BOUNDARY_MUST_USE boundary_vec_Acked boundary_after_mut(boundary_vec_Acked acks, size_t count, boundary_vec_Acked *acks_out, snek_status *status);

uint64_t boundary_crossing_cases(snek_buf bytes);

uint64_t boundary_crossing_cases_ref(snek_bytes_arg bytes, snek_status *status);

BOUNDARY_MUST_USE snek_buf boundary_cut(snek_buf bytes, size_t at, snek_buf *bytes_out);

BOUNDARY_MUST_USE bool boundary_decode(snek_buf bytes, boundary_Signal *out, boundary_Refused *err);

BOUNDARY_MUST_USE bool boundary_decode_ref(snek_bytes_arg bytes, boundary_Signal *out, boundary_Refused *err, snek_status *status);

void boundary_encode(boundary_Signal signal, snek_buf out_, snek_buf *out_out);

BOUNDARY_MUST_USE snek_buf boundary_extended(snek_buf first, snek_buf second);

BOUNDARY_MUST_USE snek_buf boundary_extended_ref(snek_buf first, snek_bytes_arg second, snek_status *status);

void boundary_halve(boundary_vec_Acked acks, boundary_vec_Acked *acks_out, snek_status *status);

BOUNDARY_MUST_USE boundary_Part *boundary_part(snek_buf bytes, boundary_vec_Acked acks, snek_status *status);

boundary_Only boundary_swapped(boundary_Only it);

BOUNDARY_MUST_USE boundary_Event *boundary_turned(boundary_Event *event, snek_status *status);

uint64_t boundary_unused(boundary_vec_Acked acks, snek_status *status);

uint64_t boundary_weight(boundary_Event *event, snek_status *status);

uint64_t boundary_hash(snek_buf bytes);

uint64_t boundary_hash_ref(snek_bytes_arg bytes, snek_status *status);

BOUNDARY_MUST_USE boundary_Journal *boundary_joined(boundary_Journal *first, const boundary_Journal *second, snek_status *status);

boundary_Journal_ref boundary_longer_ref(boundary_Journal_ref left, boundary_Journal_ref right, snek_status *status);

uint64_t boundary_owned_cases(snek_buf bytes);

uint64_t boundary_owned_cases_ref(snek_bytes_arg bytes, snek_status *status);

uint64_t boundary_returned(void);

BOUNDARY_MUST_USE boundary_Bag *boundary_bag(void);

BOUNDARY_MUST_USE snek_buf boundary_last(const boundary_Bag *bag, snek_status *status);

snek_bytes_ref boundary_last_ref(boundary_Bag_ref bag, snek_status *status);

BOUNDARY_MUST_USE bool boundary_latest(boundary_vec_Stamp stamps, uint32_t *out, boundary_Fault *err);

boundary_Stamp boundary_paid(boundary_Stamp stamp, uint32_t days);

uint64_t boundary_parcels_cases(snek_buf bytes);

uint64_t boundary_parcels_cases_ref(snek_bytes_arg bytes, snek_status *status);

uint16_t boundary_price(boundary_Weight weight);

size_t boundary_put(boundary_Bag *bag, snek_buf thing, snek_status *status);

size_t boundary_put_ref(boundary_Bag_mut bag, snek_bytes_arg thing, snek_status *status);

BOUNDARY_MUST_USE boundary_Slip *boundary_slip(snek_buf bytes);

uint64_t boundary_slip_number(const boundary_Slip *slip, snek_status *status);

BOUNDARY_MUST_USE bool boundary_weighed(uint16_t grams, boundary_Weight *out, boundary_Fault *err);

void boundary_add_sample(boundary_vec_Sample samples, boundary_Sample sample, boundary_vec_Sample *samples_out);

BOUNDARY_MUST_USE boundary_vec_Sample boundary_chosen(boundary_vec_Sample samples, void (*choose)(void *data, boundary_Sample, boundary_tuple_u8_array_u8_2, boundary_option_Sample_slot *), void *choose_data);

void boundary_coded(snek_buf bytes, boundary_array_u8_4 key, size_t room, uint32_t *out0, snek_buf *out1, boundary_result_usize_usize *out2);

void boundary_coded_ref(snek_bytes_arg bytes, boundary_array_u8_4 key, size_t room, uint32_t *out0, snek_buf *out1, boundary_result_usize_usize *out2, snek_status *status);

boundary_option_Sample boundary_last_mut(boundary_vec_Sample samples, boundary_vec_Sample *samples_out);

BOUNDARY_MUST_USE boundary_Shelf *boundary_last_shelf(boundary_vec_Shelf shelves, snek_status *status);

BOUNDARY_MUST_USE snek_buf boundary_piped(snek_buf bytes, snek_buf (*pipe)(void *data, snek_buf), void *pipe_data);

BOUNDARY_MUST_USE snek_buf boundary_piped_ref(snek_bytes_arg bytes, snek_buf (*pipe)(void *data, snek_buf), void *pipe_data, snek_status *status);

void boundary_repeat(snek_buf text, snek_buf *text_out);

uint64_t boundary_samples_number(boundary_vec_Sample samples);

BOUNDARY_MUST_USE boundary_Scale boundary_scaled(boundary_Scale it);

BOUNDARY_MUST_USE boundary_Message boundary_sent(boundary_Message message, void (*send)(void *data, boundary_Message, boundary_Column, boundary_result_Message_string_slot *), void *send_data);

BOUNDARY_MUST_USE snek_buf boundary_sentence(boundary_vec_string words);

BOUNDARY_MUST_USE boundary_vec_Shelf boundary_shelves(snek_buf bytes);

BOUNDARY_MUST_USE boundary_vec_Shelf boundary_shelves_ref(snek_bytes_arg bytes, snek_status *status);

void boundary_turn(boundary_Kind kind, boundary_Kind *kind_out);

uint64_t boundary_values_cases(snek_buf bytes);

uint64_t boundary_values_cases_ref(snek_bytes_arg bytes, snek_status *status);

boundary_option_Wide boundary_widest(boundary_vec_Wide all);

BOUNDARY_MUST_USE boundary_vec_string boundary_words(snek_buf text);

BOUNDARY_MUST_USE boundary_vec_string boundary_words_ref(snek_str_arg text, snek_status *status);
