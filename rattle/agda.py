"""Translates definitions of moq's `route-algebra` from Agda to AnTT, for `algebra.py`.

It starts at the names it is asked for and translates whatever they use, so a definition is either translated or no part
of the rule. It refuses all that it doesn't know: a name, an operator, or a shape of a clause. What Agda's libraries and
`Order.agda` define is in `Agda.antt`, by hand. `LIBRARY` names it, and `MODELLED` is the Agda that some of it stands for."""

import re
import sys

# What a name of a library is in `Agda.antt` or in AnTT, and which of its arguments are proofs, which we drop.
LIBRARY = {
    "Set": "Type 0", "Bool": "Bool", "true": "true", "false": "false", "not": "not",
    "ℕ": "ℕ", "suc": "suc",
    "List": "List", "[]": "[]", "map": "mapped", "any": "any", "zip": "zipped", "null": "is_empty", "length": "length",
    "Maybe": "Option", "nothing": "none", "just": "some",
    "proj₁": "first_of_two", "proj₂": "second_of_two",
    "⊤": "Unit {0}", "tt": "tt",
    "Path": "Path", "Edge": "Edge",
    "Ordered": "Ordered", "nat": "nat", "newest": "newest", "bool": "bool", "lex": "lex", "list": "list", "keyed": "keyed",
}  # fmt: skip
PROOFS = {"keyed": 1}
# How tightly each operator binds, on which side it nests, and what it is.
OPERATORS = {
    "→": (1, "right", "→"), "×": (2, "right", "×"), ",": (4, "right", ","),
    "≡ᵇ": (4, None, "eqb"), "<ᵇ": (4, None, "ltb"), "≤ᵇ": (4, None, "leb"), "⇿?": (4, None, "leads_to"), "∈ₚ?": (4, None, "is_on"),
    "∷": (5, "right", "∷"), "∨": (5, "right", "||"), "∧": (6, "right", "&&"), "+": (6, "left", "+"), "⊔": (6, "left", "max"),
    "%": (7, "left", "%"), "/": (7, "left", "/"),
    "∈ᵇ": (20, None, None), "⊕": (7, "left", None), "≡": (4, None, "≡"),
}  # fmt: skip
INFIX = {"→", "×", "∷", "||", "&&", "+", "≡", "%", "/"}
TWO_NUMBERS = {"≡ᵇ", "<ᵇ", "≤ᵇ"}

# The Agda that `Agda.antt` and `LEAST` stand for. If one changes, look at its model again.
MODELLED = {
    "Order.agda": """
bool : Ordered Bool
bool = record { _≤_ = Boolᵇ._≤_ ; isDecTotalOrder = Bool.≤-isDecTotalOrder }

nat : Ordered ℕ
nat = record { _≤_ = ℕᵇ._≤_ ; isDecTotalOrder = ℕ.≤-isDecTotalOrder }

lex : ∀ {A B : Set} → Ordered A → Ordered B → Ordered (A × B)
lex OA OB = via≡ ≡×≡⇒≡ ≡⇒≡×≡ (ProductLex.×-isDecTotalOrder OA.isDecTotalOrder OB.isDecTotalOrder)

list : ∀ {A : Set} → Ordered A → Ordered (List A)
list OA = via≡ Pointwise-≡⇒≡ ≡⇒Pointwise-≡ (ListLex.≤-isDecTotalOrder OA.isDecTotalOrder)

keyed : ∀ {A B : Set} (f : A → B) → (∀ {x y} → f x ≡ f y → x ≡ y) → Ordered B → Ordered A
keyed f inj OB = record
  { _≤_             = λ x y → f x OB.≤ f y

newest : Ordered ℕ
newest = record { _≤_ = flip ℕᵇ._≤_ ; isDecTotalOrder = Flip.isDecTotalOrder ℕ.≤-isDecTotalOrder }
""",
    "Route.agda": """
OC : Ordered ⊤
OC = record { _≤_ = _≡_ ; isDecTotalOrder = Unit.≡-isDecTotalOrder }
""",
    "Increasing.agda": """
data Weight : Set where
  invalid : Weight
  valid   : Valid → Weight

  data _≤ᵣ_ : Rel Weight 0ℓ where
    below-invalid : ∀ {r} → r ≤ᵣ invalid
    below         : ∀ {v w} → v OV.≤ w → valid v ≤ᵣ valid w

  -- A node keeps the lower of two routes.
  open Min ≤ᵣ-totalOrder public using () renaming (_⊓_ to _⊕_)
""",
}
WEIGHT = """pub data Weight : Type 0 where
  invalid : Weight
  valid : Valid → Weight"""
# `_⊕_`, the lower of two in the order `_≤ᵣ_`.
LEAST = """abbrev pub least : Weight → Weight → Weight
least invalid other = other
least (valid one) invalid = valid one
least (valid one) (valid other) = cond (OV.below one other) (valid one) (valid other)"""


def refuse(what):
    sys.exit(f"agda.py: can't translate {what}")


# ---- Terms: a name, ("app", f, x), ("op", name, x, y), ("left", name, x), ("right", name, y), ("lam", pattern, body), ("if", a, b, c)


def parse(text):
    tokens = re.findall(r"[()]|(?<![^\s()]),(?![^\s()])|[^\s()]+", text)
    at = 0

    def peek():
        return tokens[at] if at < len(tokens) else None

    def take(wanted=None):
        nonlocal at
        it = peek()
        if it is None or wanted not in (None, it):
            refuse(f"`{text}`, where `{it}` stands for {wanted or 'a term'}")
        at += 1
        return it

    def operator(token):
        return token in OPERATORS

    def atom():
        it = take()
        if it != "(":
            if it in (")", "=", "|", "{", "}", ":", "∀", "...") or "{" in it or "@" in it:
                refuse(f"`{it}` in `{text}`")
            return it
        # `(_∈ᵇ x)`
        if peek().startswith("_") and operator(peek()[1:]):
            name = take()[1:]
            other = term(OPERATORS[name][0] + 1)
            take(")")
            return ("right", name, other)
        inner = term(0, in_section=True)
        take(")")
        return inner

    def application():
        it = atom()
        while peek() is not None and peek() not in (")", "then", "else", "λ") and not operator(peek()) and not section(peek()):
            it = ("app", it, atom())
        return ("app", it, term(0)) if peek() == "λ" else it

    def section(token):
        return token.endswith("_") and operator(token[:-1])

    def term(least, in_section=False):
        if peek() == "λ":
            take()
            patterns = []
            while peek() != "→":
                patterns.append(atom())
            take("→")
            body = term(0)
            for pattern in reversed(patterns):
                body = ("lam", pattern, body)
            return body
        if peek() == "if":
            take()
            test = term(0)
            take("then")
            yes = term(0)
            take("else")
            return ("if", test, yes, term(0))
        it = application()
        if in_section and peek() is not None and section(peek()):
            return ("left", take()[:-1], it)
        while operator(peek()) and OPERATORS[peek()][0] >= least:
            name = take()
            binds, side, _ = OPERATORS[name]
            it = ("op", name, it, term(binds if side == "right" else binds + 1))
            if side is None and operator(peek()) and OPERATORS[peek()][0] == binds:
                refuse(f"`{text}`, which nests operators that don't")
        return it

    it = term(0)
    if peek() is not None:
        refuse(f"`{peek()}` in `{text}`")
    return it


def spine(it):
    """What is applied, and to what."""
    args = []
    while it[0] == "app" and not isinstance(it, str):
        args.insert(0, it[2])
        it = it[1]
    return it, args


# ---- Modules


def blocks(lines):
    """Splits lines into declarations, each a first line and those that are deeper."""
    lines = [re.sub(r"(^|\s)--.*", "", line).rstrip() for line in lines]
    lines = [line for line in lines if line]
    found = []
    for line in lines:
        if found and len(line) - len(line.lstrip()) > len(lines[0]) - len(lines[0].lstrip()):
            found[-1].append(line)
        else:
            found.append([line])
    return found


class Module:
    """The declarations of a file or of a module in it, by name. It parses none until one is asked for."""

    def __init__(self, name, lines, telescope=""):
        self.name = name
        self.types, self.clauses, self.values, self.records, self.modules = {}, {}, {}, {}, {}
        self.opened, self.parameters = [], self.telescope(telescope)
        self.read(lines)

    @staticmethod
    def telescope(text):
        found = re.findall(r"\((\S[^:()]*?) : ((?:[^()]|\([^()]*\))*)\)", text)
        return {name: kind for names, kind in found for name in names.split()}

    def read(self, lines):
        last = None
        for block in blocks(lines):
            head, rest = block[0].strip(), block[1:]
            words = head.split()
            if words[0] in ("private", "module") and (whole := " ".join(it.strip() for it in block)):
                if words[0] == "private" or words[1] == "_":
                    self.read(rest)
                elif alias := re.fullmatch(r"module (\S+) = (.*)", whole):
                    self.modules[alias[1]] = alias[2]
                else:
                    end = next(i for i, it in enumerate(block) if it.endswith("where"))
                    title = " ".join(it.strip() for it in block[: end + 1])
                    named, given = re.fullmatch(r"module (\S+)(.*) where", title).groups()
                    # A file's own module has the rest of it, which isn't deeper.
                    self.modules[named] = Module(named, block[end + 1 :], given)
            elif words[0] == "record":
                self.records[words[1]] = self.record(block)
            elif words[0] in ("open", "import"):
                self.opened.append(" ".join(it.strip() for it in block))
            elif words[0] in ("infix", "infixl", "infixr"):
                if any(it.strip("_") in OPERATORS for it in words[2:]):
                    refuse(f"`{head}`, as `OPERATORS` says how that binds")
            elif words[0] == "data":
                self.types[words[1]] = "data"
            elif words[0] == "...":
                self.clauses[last][-1] += [it.strip() for it in block]
            elif signature := re.fullmatch(r"([^=(){}:]+?) : (.*)", " ".join(it.strip() for it in block)):
                for last in signature[1].split():
                    self.types[last], self.clauses[last] = signature[2], []
            elif len(words) > 1 and words[1] == "=" and words[0] not in self.clauses:
                # It has no type, so we write its value where it is used.
                self.values[words[0]] = " ".join(it.strip() for it in block).split(" = ", 1)[1]
            else:
                # A clause may define an operator, whose name isn't first.
                name = words[0] if words[0] in self.clauses else last
                if name is None or not (words[0] == name or name.strip("_") in words):
                    refuse(f"`{head}` in {self.name}")
                self.clauses[name].append([it.strip() for it in block])

    @staticmethod
    def record(block):
        """Its constructor, and the types of its fields."""
        maker, fields, inside = None, {}, False
        for line in block[1:]:
            words = line.split()
            if words[0] == "constructor":
                maker = words[1]
            elif words == ["field"]:
                inside = True
            elif words[0] == "open":
                continue
            elif inside and ":" in words:
                at = words.index(":")
                for name in words[:at]:
                    fields[name] = " ".join(words[at + 1 :])
            else:
                refuse(f"`{line.strip()}` in `{block[0]}`")
        return maker, fields


def load(folder, file):
    text = (folder / file).read_text()
    flat = " ".join(line for line in re.sub(r"(^|\s)--.*", "", text, flags=re.M).split())
    for model in re.split(r"\n\n", MODELLED.get(file, "").strip()):
        wanted = " ".join(re.sub(r"(^|\s)--.*", "", model, flags=re.M).split())
        if wanted not in flat:
            refuse(f"{file}, where this is what `Agda.antt` or `LEAST` has by hand, but it changed:\n{model}")
    lines = text.splitlines()
    start = next(i for i, line in enumerate(lines) if re.match(r"module \w+", line))
    end = next(i for i in range(start, len(lines)) if re.sub(r"\s--.*", "", lines[i]).endswith("where"))
    title = " ".join(re.sub(r"(^|\s)--.*", "", line).strip() for line in lines[start : end + 1])
    return Module(file.removesuffix(".agda"), lines[end + 1 :], title)


# ---- Translation


class Translator:
    """Writes one instance of `Increasing.agda` and its `Rule`: `Route.agda` or `Claim.agda`."""

    def __init__(self, folder, file):
        self.order, self.level, self.shared = load(folder, "Order.agda"), load(folder, file), load(folder, "Increasing.agda")
        self.rule = self.shared.modules["Rule"]
        # What we wrote, by name, and whether it depends on a parameter of the level, such as how Agda names nodes.
        self.out, self.written, self.dependent = [], {}, set()
        # Which definition of Agda's each is.
        self.origins = {}
        self.fresh = 0
        # What the level gives `Increasing` and `Rule`.
        [line] = [it for it in self.level.opened if it.startswith("open import Increasing ")]
        [use] = [it for it in self.level.opened if it.startswith("open Rule ")]
        if use != "open Rule policy public" or not line.endswith(" public"):
            refuse(f"`{use}` and `{line}`")
        self.given = dict(zip(self.shared.parameters, self.arguments(line), strict=True))
        # `C` and `E` are what these are of.
        self.sets = {"C": self.level.types["OC"].removeprefix("Ordered "), "E": self.level.types["e₀"]}
        [body] = self.level.clauses["policy"]
        fields = " ".join(body).removeprefix("policy = record { ").removesuffix("}").split(" ; ")
        self.policy = dict(it.split("=", 1) for it in fields)
        self.policy = {name.strip(): text.strip() for name, text in self.policy.items()}

    @staticmethod
    def arguments(line):
        """Those of `line` that stand in parentheses, or alone."""
        found, depth, word = [], 0, ""
        for sign in line.removeprefix("open import Increasing ").removesuffix(" public") + " ":
            depth += (sign == "(") - (sign == ")")
            if sign == " " and depth == 0:
                found.append(word)
                word = ""
            else:
                word += sign
        return found

    # -- Names

    def scope(self, name, where):
        """What a name is in a module: the text that stands for it."""
        if "." in name and len(name) > 1:
            return self.qualified(name, where)
        if where is self.rule and name in ("Link", "down", "refuses", "tag", "marks", "drains"):
            return self.policy_field(name)
        if where is self.rule or where is self.shared:
            if name in self.sets:
                return self.type(parse(self.sets[name]), self.level)
            if name in self.given and where is self.shared or name in ("OC", "OT", "e₀"):
                return f"({self.term(parse(self.given[name]), self.level, {})})"
            if name in ("Weight", "Valid", "route"):
                return self.shared_type(name)
            if name in ("invalid", "valid"):
                self.shared_type("Weight")
                return name
            if name in self.shared.records["Valid"][1]:
                return self.projection("Valid", name, self.shared)
            for module in (self.rule, self.shared):
                if name in module.clauses:
                    return self.definition(name, module)
                if name in module.values:
                    return self.term(parse(module.values[name]), module, {})
        if where is self.level:
            if name in self.level.parameters:
                return name
            if name in self.level.clauses:
                return "OC" if self.modelled(name) else self.definition(name, self.level)
            for record, (maker, _) in self.level.records.items():
                if name in (record, maker):
                    return self.record(record, self.level) if name == record else self.maker(record, self.level)
            if name in ("Weight", "Valid", "route", "invalid", "valid") or name in self.shared.records["Valid"][1]:
                return self.scope(name, self.shared)
            if name in ("extend", "trivial", "_⊕_"):
                return self.scope(name, self.rule)
            if name in self.order.clauses and name not in LIBRARY:
                return self.definition(name, self.order)
        if name == "_⊕_":
            return self.least()
        if name in LIBRARY:
            return LIBRARY[name]
        if name.isdigit():
            return name
        return refuse(f"`{name}` of {where.name}, which it doesn't know")

    def modelled(self, name):
        """`OC` of routes, whose order is that of the type with one value."""
        if name == "OC" and self.level.types["OC"] == "Ordered ⊤":
            if name not in self.written:
                self.write("OC", "abbrev pub OC : Ordered (Unit {0})\nOC = unit")
            return True
        return False

    def qualified(self, name, where):
        module, field = name.split(".", 1)
        if module == "Ordered" and field in ("_≤?_", "_≤_"):
            return "Ordered.below"
        if module == "P" and where is self.rule:
            return self.policy_field(field)
        record = where.modules.get(module)
        if isinstance(record, str) and record in where.records and field in where.records[record][1]:
            return self.projection(record, field, where)
        return refuse(f"`{name}` of {where.name}")

    # -- Declarations, each written once and after what it uses

    def write(self, name, text):
        if name in self.written:
            refuse(f"two things named `{name}`")
        self.written[name] = set(re.findall(r"[^\s().,]+", text)) & (self.level.parameters.keys() | self.dependent) != set()
        if self.written[name]:
            self.dependent.add(name)
        self.out.append((name, text))
        return name

    def least(self):
        if "least" not in self.written:
            self.definition("OV", self.rule)
            self.shared_type("Weight")
            self.write("least", "-- `_⊕_`\n" + LEAST)
        return "least"

    def shared_type(self, name):
        if name == "Weight":
            if name not in self.written:
                self.record("Valid", self.shared)
                self.write("Weight", WEIGHT)
            return name
        return self.record("Valid", self.shared) if name == "Valid" else self.maker("Valid", self.shared)

    def record(self, name, where):
        if name not in self.written:
            maker, fields = where.records[name]
            types = {field: self.type(parse(kind), where) for field, kind in fields.items()}
            lines = [f"pub record {name} : Type 0 where", *(f"  pub {field} : {kind}" for field, kind in types.items())]
            args = " ".join(f"v{i}" for i in range(len(fields)))
            values = "; ".join(f"{field} = v{i}" for i, field in enumerate(fields))
            lines += ["", f"abbrev pub {maker} : {' → '.join(f'({kind})' for kind in types.values())} → {name}", f"{maker} {args} = record {{ {values} }}"]
            self.write(name, "\n".join(lines))
        return name

    def maker(self, name, where):
        self.record(name, where)
        return where.records[name][0]

    def projection(self, record, field, where):
        return ("field", self.record(record, where), field)

    def policy_field(self, name):
        if name == "Link":
            return self.term(parse(self.policy[name]), self.level, {})
        ours = f"policy-{name}"
        if ours not in self.written:
            if name not in self.policy:
                refuse(f"`{name}` of the policy")
            _, fields = self.policy_record()
            kind = self.type(parse(fields[name]), self.rule)
            self.write(ours, f"abbrev pub {ours} : {kind}\n{ours} = {self.term(parse(self.policy[name]), self.level, {})}")
        return ours

    def policy_record(self):
        return self.shared.records["Policy"]

    def definition(self, name, where):
        ours = name.strip("_").replace("∈ᵇ", "is_in")
        if self.origins.setdefault(ours, (where.name, name)) != (where.name, name):
            refuse(f"`{name}` of {where.name}, since {self.origins[ours][0]} has another")
        if ours in self.written:
            return ours
        if not where.clauses[name]:
            refuse(f"`{name}` of {where.name}, which has no clause")
        kind = where.types[name]
        lines = []
        for clause in where.clauses[name]:
            if name.startswith("_"):
                clause = self.prefixed(name, clause)
            lines += self.clause(ours, clause, where)
        self.write(ours, f"abbrev pub {ours} : {self.type(parse(kind), where)}\n" + "\n".join(lines))
        return ours

    @staticmethod
    def prefixed(name, clause):
        left, right = clause[0].split(" = ", 1)
        one, other = left.split(f" {name.strip('_')} ")
        return [f"{name} {one} {other} = {right}", *clause[1:]]

    def clause(self, ours, lines, where):
        """`f p q = body`, `f p q = body where ...`, or `f p q with x | y` and then a table."""
        outer = lines[: lines.index("where")] if "where" in lines else lines
        table = any(it.startswith("...") for it in outer)
        if table:
            whole = " ".join(lines)
            head, *rows = re.split(r"\s\.\.\.\s", whole)
            left, tests = head.split(" with ")
            rows = [it.split(" = ", 1) for it in rows]
            rows = [([" ".join(word.split()) for word in marks.strip("| ").split("|")], body) for marks, body in rows]
            local = {}
        else:
            whole = " ".join("\n" if it == "where" else it for it in lines)
            whole, _, inner = whole.partition("\n")
            left, body = whole.split(" = ", 1)
            local = self.local(ours, inner, lines, where) if inner else {}
        shown, names = [], {}
        _, args = spine(parse(left))
        for arg in args:
            shown.append(self.pattern(arg, where, names, is_nested=False))
        if table:
            tests = [self.term(parse(it), where, names) for it in tests.split(" | ")]
            text = self.table(tests, rows, where, names)
        else:
            text = self.term(parse(body), where, names | local)
        return [" ".join([ours, *shown, "=", text])]

    def table(self, tests, rows, where, names):
        """The first row that fits, as tests of one Boolean after the other. Each has to be in the table."""
        if not rows:
            refuse(f"a `with` of {where.name} that misses a case")
        if not tests:
            return self.term(parse(rows[0][1]), where, names)
        sides = []
        for signs in (("yes _", "true"), ("no _", "false")):
            fit = [(marks[1:], body) for marks, body in rows if marks[0] == "_" or marks[0] in signs]
            sides.append(self.table(tests[1:], fit, where, names))
        for marks, _ in rows:
            if marks[0] not in ("_", "yes _", "no _", "true", "false"):
                refuse(f"the pattern `{marks[0]}` of {where.name}")
        return f"(cond {tests[0]} {sides[0]} {sides[1]})"

    def local(self, owner, inner, lines, where):
        """The functions of a `where` that we use, each with one clause that always fits, as functions without a name."""
        inside = Module(f"a `where` of {where.name}", lines[lines.index("where") + 1 :])
        found = {}
        for name, clauses in inside.clauses.items():
            found[name] = ("local", f"{owner}-{name}", name, inside, where)
        return found

    # -- Patterns. A pair or a record always fits, so we name the whole and write its parts as projections.

    def pattern(self, it, where, names, is_nested):
        head, args = spine(it)
        if head in ("valid", "just") and len(args) == 1:
            return f"({LIBRARY.get(head) or self.scope(head, where)} {self.pattern(args[0], where, names, True)})"
        if head in ("nothing", "invalid") and not args:
            return LIBRARY.get(head) or self.scope(head, where)
        if head == "_":
            return "_"
        if isinstance(head, str) and not args and not self.is_constructor(head, where):
            names[head] = head
            return head
        self.fresh += 1
        whole = f"it{self.fresh}"
        self.parts(it, whole, where, names)
        return whole

    def is_constructor(self, name, where):
        return name in ("true", "false", "[]", "suc", "zero", "yes", "no", "tt", "refl") or any(name == maker for maker, _ in where.records.values())

    def parts(self, it, whole, where, names):
        """What each name of a pattern that always fits is, of the value `whole`."""
        head, args = spine(it)
        if head == "_" and not args:
            return
        if isinstance(head, tuple) and head[0] == "op" and head[1] == ",":
            self.parts(head[2], f"{whole}.0", where, names)
            self.parts(head[3], f"{whole}.1", where, names)
            return
        if isinstance(head, str) and args:
            for maker, fields in where.records.values():
                if maker == head and len(fields) == len(args):
                    for arg, field in zip(args, fields):
                        self.parts(arg, f"{whole}.{field}", where, names)
                    return
        if isinstance(head, str) and not args and not self.is_constructor(head, where) and head not in LIBRARY:
            names[head] = whole
            return
        refuse(f"the pattern `{it}` of {where.name}")

    # -- Types and terms

    def type(self, it, where):
        return self.term(it, where, {})

    def term(self, it, where, names):
        if isinstance(it, str):
            text = names[it] if it in names else self.scope(it, where)
            if isinstance(text, tuple) and text[0] == "field":
                return f"(λ (it : {text[1]}). it.{text[2]})"
            return self.lifted(text, names) if isinstance(text, tuple) else text
        kind = it[0]
        if kind == "app":
            return self.application(it, where, names)
        if kind == "op":
            return self.operation(it[1], self.term(it[2], where, names), self.term(it[3], where, names), where)
        if kind == "if":
            return f"(cond {' '.join(self.term(part, where, names) for part in it[1:])})"
        if kind in ("left", "right"):
            other = self.term(it[2], where, names)
            args = (other, "it") if kind == "left" else ("it", other)
            return f"(λ (it : {self.side(it[1], where, 1 if kind == 'left' else 0)}). {self.operation(it[1], *args, where)})"
        self.fresh += 1
        whole, inner = f"it{self.fresh}", dict(names)
        self.parts(it[1], whole, where, inner)
        return f"(λ {whole}. {self.term(it[2], where, inner)})"

    def side(self, name, where, at):
        """The type of an operator's side."""
        if name in TWO_NUMBERS:
            return "ℕ"
        kinds = where.types[f"_{name}_"].split(" → ")
        return self.type(parse(kinds[at]), where)

    def lifted(self, local, names):
        """A function of a `where`, written where it is used."""
        _, ours, name, inside, where = local
        clauses = inside.clauses[name]
        first = inside.types[name].split(" → ")[0]
        if len(clauses) != 1 or " with " in " ".join(clauses[0]):
            return self.top(ours, name, inside, where)
        left, body = " ".join(clauses[0]).split(" = ", 1)
        _, args = spine(parse(left))
        if len(args) != 1:
            refuse(f"`{name}` of {inside.name}")
        self.fresh += 1
        whole, inner = f"it{self.fresh}", dict(names)
        self.parts(args[0], whole, where, inner)
        return f"(λ ({whole} : {self.type(parse(first), where)}). {self.term(parse(body), where, inner)})"

    def top(self, ours, name, inside, where):
        """A function of a `where` with more clauses. It sees none of what is around it, or we refuse a name in it."""
        if ours not in self.written:
            lines = [line for clause in inside.clauses[name] for line in self.clause(ours, clause, where)]
            self.write(ours, f"abbrev pub {ours} : {self.type(parse(inside.types[name]), where)}\n" + "\n".join(lines))
        return ours

    def operation(self, name, one, other, where):
        ours = OPERATORS[name][2]
        if name == ",":
            return f"({one}, {other})"
        if ours is None:
            ours = self.scope(f"_{name}_", where)
        return f"({one} {ours} {other})" if ours in INFIX else f"({ours} {one} {other})"

    def application(self, it, where, names):
        head, args = spine(it)
        # `does` of what decides a relation is what our model of it is.
        if head == "does" and len(args) == 1:
            return self.term(args[0], where, names)
        drop = PROOFS.get(head) if head in LIBRARY and head not in names else None
        args = [self.term(arg, where, names) for i, arg in enumerate(args) if i != drop]
        if isinstance(head, str) and head not in names:
            text = self.scope(head, where)
            if isinstance(text, tuple):
                if len(args) != 1:
                    refuse(f"`{head}` of {len(args)} arguments")
                return f"{args[0]}.{text[2]}" if re.fullmatch(r"[\w.-]+", args[0]) else f"({args[0]}).{text[2]}"
            if text == "Ordered.below":
                return f"({args[0]}.below {' '.join(args[1:])})"
            return f"({text} {' '.join(args)})"
        return f"({self.term(head, where, names)} {' '.join(args)})"


def tidy(text):
    """Without the parentheses around one word."""
    return re.sub(r"(?<=[\s(])\(([^\s()]+)\)", r"\1", text)


def translate(folder, file, cases, named=None):
    """The level of this file, and then its cases, whose Agda opens `named` if it gives the level's parameters."""
    it = Translator(folder, file)
    for name in ("trivial", "extend", "_⊕_"):
        it.scope(name, it.level)
    values = {}
    if named:
        names = load(folder, named)
        for name in it.level.parameters:
            [[clause]] = names.clauses[name]
            left, body = clause.split(" = ")
            _, args = spine(parse(left))
            values[name] = f"(λ (it : ℕ). {it.term(parse(body), names, {args[0]: 'it'})})"
    text = [text for name, text in it.out if name not in it.dependent]
    if it.dependent:
        [kind] = set(it.level.parameters.values())
        text.append(f"mod _ ({' '.join(it.level.parameters)} : {it.type(parse(kind), it.level)}) where")
        text += [re.sub(r"^(?=.)", "  ", text, flags=re.M) for name, text in it.out if name in it.dependent]
        text += [f"abbrev pub named-{name} : ℕ → ℕ\nnamed-{name} = {value}" for name, value in values.items()]
    given = " ".join(f"named-{name}" for name in values)
    count = len(it.out)
    for at, case in enumerate(cases, 1):
        case = it.term(parse(" ".join(case.split())), it.level, {})[1:-1].replace(" ≡ ", "\n    ≡ ")
        case = re.sub(r"[^\s()]+", lambda word: f"{word[0]} {given}" if word[0] in it.dependent else word[0], case)
        text.append(f"case-{at} : {case}\ncase-{at} = refl")
    assert count == len(it.out)
    return tidy("\n\n".join(text)) + "\n"
