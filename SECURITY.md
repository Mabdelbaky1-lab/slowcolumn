# Security

SlowColumn reads files that come from anywhere, so a file must never be able to do more than to be read.

- The engine cannot open a file or a connection: it is built without the standard library and without unsafe code, and it gets its bytes from outside.
- The page forbids itself every connection (`connect-src 'none'`), and names out of a file are only ever text.
- Every size, checksum and address inside a file is checked before it is used.

Did you find a way around one of these? Please report it privately: on the page of this project on GitHub choose **Security**, then **Report a vulnerability**. Do not attach a file of
your company. A small invented one that shows the same thing helps most.
