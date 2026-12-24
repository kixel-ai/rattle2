"""Bugs for `rattle/bugs.py` to plant in `moq_auth` and below it. Most would grant more than a token, a scope or an auth server
does."""

# crate: a file, what to replace, by what, what Rattle says of it (the function whose goal it can't prove, and the goal), and
# whose recorded inputs show it, if any do.
BUGS = {
    "paths": [
        # Takes an escaped `/` for the end of a segment, so `a\` is above `a\/b`.
        ("strip.rt", "Some(b'/') if !escaped =>", "Some(b'/') =>", "strip-strip_prefix", "returns", "claims"),
    ],
    "kixel_net": [
        # `foo` covers `foobar`.
        ("prefix.rt", "Some(rest) => self.is_empty() || rest.is_empty() || rest.starts_with('/'),", "Some(_) => true,",
         "prefix-impl-Prefix-contains", "returns", "claims"),
        # A prefix beside the root is seen from it all the same.
        ("prefix.rt", "                Some(_) => return None,", "                Some(_) => {}",
         "prefix-impl-Prefix-rebase", "loop-theirs-preserved-2", "claims"),
        # All of the root becomes all.
        ("prefix.rt", "        if self.is_empty() {\n            return Ok(root);", "        if self.is_empty() {\n            return Ok(Prefix::all());",
         "prefix-impl-Prefix-rooted", "returns-then-is_empty-2", "claims"),
        # A set covers another if it covers its last member.
        ("prefix.rt", "            if !self.holds(prefix) {\n                return false;\n            }\n        }\n        true",
         "            if !self.holds(prefix) && other.members.len() == 1 {\n                return false;\n            }\n        }\n        true",
         "prefix-impl-Prefixes-covers", "loop-prefix-preserved", "claims"),
    ],
    "moq_auth": [
        # A language without Rust's types gets what a session may subscribe to as what it may publish.
        ("decide.rt", "Permissions { publish: texts(&it.publish), subscribe: texts(&it.subscribe) }",
         "Permissions { publish: texts(&it.subscribe), subscribe: texts(&it.subscribe) }", "decide-permissions", "returns", "claims"),
        # A scope that can't be read allows everything. moq-auth has no such scope, so nothing recorded shows it.
        ("decide.rt", "            _ => false,", "            _ => true,", "decide-impl-Scope-allows", "returns-clause-publish", None),
        # What a key may publish is what its tokens may subscribe to.
        ("claims.rt", "&& covers(&self.subscribe, &self.root,", "&& covers(&self.publish, &self.root,",
         "claims-impl-Scope-allows", "returns-clause-subscribe", "claims"),
        # The token's prefixes are taken for the scope's own.
        ("claims.rt", "requested.rooted(claimed) else", "requested.rooted(root) else", "claims-covers", "returns", "claims"),
        # A subscriber may publish.
        ("claims.rt", "let publish = seen_from(&self.publish.path, place)?;", "let publish = seen_from(&self.subscribe.path, place)?;",
         "claims-impl-Claims-authorize", "returns-clause-publish", "claims"),
        # Above its root, a token grants as if it had none.
        ("claims.rt", "Place::Above(prefix) => match prefixes.rooted(prefix) {", "Place::Above(_) => match prefixes.rooted(\"\") {",
         "claims-seen_from", "returns", "claims"),
        # A path beside the root is taken for the root.
        ("claims.rt", "        Some(prefix) => Some(Place::Above(prefix)),\n        None => None,",
         "        Some(prefix) => Some(Place::Above(prefix)),\n        None => Some(Place::Within(\"\")),", "claims-place", "returns", "claims"),
        # `foo/**` is everything.
        ("wire.rt", "Some(head) if !head.is_empty() => head,", "Some(head) if !head.is_empty() => \"\",", "wire-read", "returns", "text"),
        # A link that isn't a peer's is a link all the same.
        ("wire.rt", "        (Some(link), Some(false)) => Err(format!(\"`link` is {} but `peer` is false\", link.as_str())),",
         "        (Some(link), Some(false)) => Ok(Some(link)),", "wire-link", "returns-clause-refused", "wire"),
        # A not-before time is written earlier than it is.
        ("wire.rt", "if nanos % NANOS > 0 { nanos / NANOS + 1 } else { nanos / NANOS }", "nanos / NANOS",
         "wire-seconds_after", "returns", "wire"),
        # A grant that has expired lasts as long again.
        ("grant.rt", "expires.saturating_duration_since(wall)", "wall.saturating_duration_since(expires)",
         "grant-impl-Grant-deadline", "returns", "lease"),
        # A grant is good in the instant that it expires.
        ("grant.rt", "if expires <= wall {", "if expires < wall {", "grant-impl-Grant-validate", "returns-clause-fresh", None),
        # The re-check comes first, and puts off the end.
        ("lease.rt", "            if at <= now {\n                return Some(Due::Expired);",
         "            if at <= now && self.next.is_none() {\n                return Some(Due::Expired);",
         "lease-impl-Clock-due", "returns-clause-expired", "lease"),
        # A failure waits up to two minutes.
        ("lease.rt", "else if jitter > 1250 { 1250 }", "else if jitter > 0 { 2000 }", "lease-jittered", "returns", "lease"),
        # A grant that comes after the end is taken.
        ("lease.rt", "        if self.closed.is_some() {\n            return;\n        }\n", "", "lease-impl-Lease-renew", "returns-clause-ended",
         "lease"),
        # What ends it last is why it ended.
        ("lease.rt", "self.closed.get_or_insert(closed)", "self.closed.insert(closed)", "lease-impl-Lease-end", "returns-clause-first",
         "lease"),
    ],
}

# The same, of what no contract speaks, so Rattle proves it.
UNSEEN = [
    # Signs a token whose root only a verifier takes.
    ("moq_auth", "decide.rt", "path::signable(root).map_err(because)", "path::validate(root).map_err(because)", "text"),
    # A key is minted for a root that no session can dial.
    ("moq_auth", "path.rt", "if root.ends_with('/') || root.contains(\"//\") {", "if root.ends_with('/') {", "text"),
    # A tier may break a metrics label.
    ("moq_auth", "tier.rt", "byte.is_ascii_alphanumeric() ||", "byte.is_ascii_graphic() ||", "text"),
    # Metadata may write to the terminal of who reads the logs.
    ("moq_auth", "grant.rt", "if has_control(key) || has_control(value) {", "if has_control(key) {", "grant"),
    # An expired credential keeps the detail of why.
    ("moq_auth", "lease.rt", "if matches!(reason, Reason::Forbidden) { refusal.detail }", "if matches!(reason, Reason::Expired) { refusal.detail }",
     "lease"),
]
