render json: {}, status: :no_content
       ^^^^^^^^ Rails/UnusedRenderContent: Do not specify body content for a response with a non-content status code
render status: 204, plain: 'ok'
                    ^^^^^^^^^^^ Rails/UnusedRenderContent: Do not specify body content for a response with a non-content status code
render 'foo', status: :continue
       ^^^^^ Rails/UnusedRenderContent: Do not specify body content for a response with a non-content status code
render :show, status: 304
       ^^^^^ Rails/UnusedRenderContent: Do not specify body content for a response with a non-content status code
