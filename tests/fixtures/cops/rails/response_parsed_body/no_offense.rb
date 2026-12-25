response.parsed_body
JSON.parse(response.body, symbolize_names: true)
JSON.parse(page_body)
Nokogiri::HTML.parse(page_body)
JSON(response.body)
body = response.body
Nokogiri::XML.parse(response.body)
