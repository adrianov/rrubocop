data = Marshal.load("{}")
               ^^^^ Security/MarshalLoad: Avoid using `Marshal.load`.

config = Marshal.restore(blob)
                 ^^^^^^^ Security/MarshalLoad: Avoid using `Marshal.restore`.

obj = ::Marshal.load(raw)
                ^^^^ Security/MarshalLoad: Avoid using `Marshal.load`.

cache = Marshal.load(payload)
                ^^^^ Security/MarshalLoad: Avoid using `Marshal.load`.
