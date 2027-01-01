import csv
import io
import numpy as np
from pathlib import Path
from . import user_namespace as un

import logging
log = logging.getLogger('prefigure')

def read(element, diagram, parent, outline_group):
    filename = element.get('filename', None)
    if filename is None:
        log.error('A <read> element needs a @filename attribute')
        return
    filename = Path(filename)
    external_root = diagram.get_external()
    if diagram.get_environment() == "pretext":
        filename = "data" / filename
    else:
        if external_root is not None:
            external_root = Path(external_root)
            filename = external_root / filename

    name = element.get('name', None)
    if name is None:
        log.error('A <read> element needs a @name attribute')
        return
    filetype = element.get('type', 'csv')

    if filetype == 'csv':
        load_csv(element, diagram, filename, name)

def load_csv(element, diagram, filename, name):
    csv_data = {}

    delimiter = element.get('delimiter',',')
    quotechar = element.get('quotechar',"'")
    str_cols  = element.get('string-columns','[]')
    str_cols = un.valid_eval(str_cols)
    str_cols  = set(str_cols)

    try:
        with open(filename, 'rb') as csvfile:
            contents = csvfile.read()
    except OSError:
        log.error(f"Unable to read the data file {filename}")
        return
    try:
        contents = contents.decode('utf-8')
    except UnicodeDecodeError:
        log.error(f"The data file {filename} is not UTF-8 text")
        return

    reader = csv.reader(io.StringIO(contents, newline=''),
                        delimiter=delimiter,
                        quotechar=quotechar)
    # a blank line gives an empty row, which we skip
    rows = [row for row in reader if len(row) > 0]
    if len(rows) == 0:
        return
    headers = rows[0]
    for row in rows[1:]:
        for i, header in enumerate(headers):
            header_list = csv_data.get(header, [])
            # a row with too few values is missing the rest
            cell = row[i] if i < len(row) else ''
            if header not in str_cols:
                try:
                    header_list.append(float(cell))
                except:
                    header_list.append(cell)
            else:
                header_list.append(cell)
            csv_data[header] = header_list

    for header in headers:
        values = csv_data.get(header, [])
        # a column of numbers with some text, such as NA, keeps its numbers
        # as numbers, so only the rows with text are lost
        numbers = [isinstance(v, float) for v in values]
        if any(numbers) and not all(numbers):
            csv_data[header] = np.array(values, dtype=object)
        else:
            csv_data[header] = np.array(values)

    un.enter_namespace(name, csv_data)
    

    

    
