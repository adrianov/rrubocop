render :foo, status: 200
                     ^^^ Rails/HttpStatus: Prefer `:ok` over `200` to define HTTP status code.

redirect_to root_url, status: 301
                              ^^^ Rails/HttpStatus: Prefer `:moved_permanently` over `301` to define HTTP status code.

head 200
     ^^^ Rails/HttpStatus: Prefer `:ok` over `200` to define HTTP status code.
