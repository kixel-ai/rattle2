import sys, collections, re
from compiler import compile_all
from programs import PROGRAMS
name=sys.argv[1]
p=[it for it in PROGRAMS if it.name==name][0]
text=p.mir().decode()
words=[m.span() for m in re.finditer(r'"[^"]*"|[A-Za-z_][A-Za-z_0-9:.]*|[0-9]+|[^\sA-Za-z_0-9]', text)]
step=int(sys.argv[2]) if len(sys.argv)>2 else 1
words=words[::step]
base=compile_all([(p.exports,p.mir())],"mir2wasm-unproved")[0].module
res=compile_all([(p.exports,(text[:a]+" bogus "+text[b:]).encode()) for a,b in words],"mir2wasm-unproved")
c=collections.Counter()
for (a,b),r in zip(words,res):
    if r.module is not None:
        line=text[text.rfind("\n",0,a)+1:text.find("\n",a)].strip()
        # the item the line is in
        start=max(text.rfind("\nfn ",0,a),text.rfind("\ntype ",0,a),0)
        item=text[start:].strip().split("(")[0].split("{")[0][:50]
        same = r.module==base
        c[(item, line[:70], text[a:b], same)]+=1
print(len(words), "words", sum(c.values()), "ignored")
for k,v in list(c.items())[:int(sys.argv[3]) if len(sys.argv)>3 else 60]: print(v,k)
