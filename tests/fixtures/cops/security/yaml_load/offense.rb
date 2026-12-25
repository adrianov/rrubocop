config = YAML.load("--- !ruby/object:Foo {}")
              ^^^^ Security/YAMLLoad: Prefer using `YAML.safe_load` over `YAML.load`.

raw = ::YAML.load_file("x.yml")

config = YAML.load(text)
              ^^^^ Security/YAMLLoad: Prefer using `YAML.safe_load` over `YAML.load`.
