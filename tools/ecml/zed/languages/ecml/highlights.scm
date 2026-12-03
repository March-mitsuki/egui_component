(comment) @comment

["import" "from" "define" "mut" "in"] @keyword
(directive_name) @keyword
["Props" "Slots" "Row" "List" "fn" (type_name)] @type

(component_name) @tag
(tag_name) @tag
(attribute_name) @attribute
(bound_name) @attribute
(event_name) @function
(slot_attribute) @label
(slot_name) @label
(prop_name) @property

[(string) (attribute_value) (expression_string)] @string
(escape) @string.escape
(entity) @string.escape
(binding) @variable
(builtin_reference) @variable.special
(boolean) @boolean
(none) @constant.builtin
(number) @number
(operator) @operator

["<" ">" "</" "/>" "{" "}" "(" ")"] @punctuation.bracket
["=" ":" "," "&"] @punctuation.delimiter
["{{" "}}"] @punctuation.special
