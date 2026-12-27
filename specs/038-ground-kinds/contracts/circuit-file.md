# Contract: Grounds in the Circuit File

One annotation line per ground, as today, with an optional kind:

```text
{"c":"#gnd1","at":[0,12],"rot":0,"mir":false}
{"c":"#gnd2","at":[4,12],"rot":0,"mir":false,"k":"chassis"}
{"c":"#gnd3","at":[8,12],"rot":0,"mir":false,"k":"digital"}
```

(Each line carries the usual annotation prefix.)

- Writing: the file version is 11 if it holds a chassis or digital ground, unless a later version
  is required by something else. Otherwise the output is byte-for-byte what it was before.
- Reading: no `k` is an ordinary ground. An unknown `k` gives an ordinary ground and a load
  warning.
- A reader that supports only version 10 refuses a version 11 file.
