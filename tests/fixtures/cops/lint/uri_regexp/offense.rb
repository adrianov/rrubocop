URI.regexp('http://example.com')
    ^^^^^^ Lint/UriRegexp: `URI.regexp('http://example.com')` is obsolete and should not be used. Instead, use `URI::DEFAULT_PARSER.make_regexp('http://example.com')`.
URI.regexp
    ^^^^^^ Lint/UriRegexp: `URI.regexp` is obsolete and should not be used. Instead, use `URI::DEFAULT_PARSER.make_regexp`.
::URI.regexp(['http', 'https'])
      ^^^^^^ Lint/UriRegexp: `::URI.regexp(['http', 'https'])` is obsolete and should not be used. Instead, use `::URI::DEFAULT_PARSER.make_regexp(['http', 'https'])`.
