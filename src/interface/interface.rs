use std::fs;
use std::path::{Path, PathBuf};

pub fn get_interface_html(directory: &str, request_path: &str) -> String {
    let mut file_list_html = String::new();
    if let Ok(entries) = fs::read_dir(directory) {
        for entry in entries {
            if let Ok(entry) = entry {
                if let Some(file_name) = entry.path().file_name() {
                    if let Some(file_name_str) = file_name.to_str() {
                        let is_directory = entry.file_type().map(|ft| ft.is_dir()).unwrap_or(false);
                        let item_type = if is_directory { "directory" } else { "file" };
                        let full_path = format!("{}/{}", request_path.trim_end_matches('/'), file_name_str);
                        let onclick = if is_directory {
                            format!("onclick=\"openDirectory('{}')\"", full_path)
                        } else {
                            format!("onclick=\"openFile('{}')\"", full_path)
                        };
                        let delete_button = if !is_directory {
                            format!("<button onclick=\"deleteFile('{}')\" class=\"delete-btn\">Supprimer</button>", full_path)
                        } else {
                            String::new()
                        };
                        file_list_html.push_str(&format!(
                            "<li class=\"file-item {}\"><a href=\"#\" {}>{}</a>{}</li>\n",
                            item_type, onclick, file_name_str, delete_button
                        ));
                    }
                }
            }
        }
    }

    format!(
        r#"
<!DOCTYPE html>
<html lang="fr">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Interface HTTP</title>
    <style>
        body {{
            font-family: Arial, sans-serif;
            line-height: 1.6;
            color: #333;
            max-width: 800px;
            margin: 0 auto;
            padding: 20px;
        }}
        h1, h2 {{
            color: #2c3e50;
        }}
        .file-list {{
            list-style-type: none;
            padding: 0;
        }}
        .file-item {{
            margin: 10px 0;
            padding: 10px;
            background-color: #f8f9fa;
            border-radius: 5px;
            display: flex;
            justify-content: space-between;
            align-items: center;
        }}
        .file-item a {{
            text-decoration: none;
            color: #3498db;
        }}
        .file-item a:hover {{
            text-decoration: underline;
        }}
        .directory::before {{
            content: '📁';
            margin-right: 10px;
        }}
        .file::before {{
            content: '📄';
            margin-right: 10px;
        }}
        .delete-btn {{
            background-color: #e74c3c;
            color: white;
            border: none;
            padding: 5px 10px;
            border-radius: 3px;
            cursor: pointer;
        }}
        .delete-btn:hover {{
            background-color: #c0392b;
        }}
        .upload-form {{
            margin-top: 20px;
            padding: 20px;
            background-color: #ecf0f1;
            border-radius: 5px;
        }}
        .upload-form input[type="file"] {{
            margin-bottom: 10px;
        }}
        .upload-form button {{
            background-color: #2ecc71;
            color: white;
            border: none;
            padding: 10px 15px;
            border-radius: 3px;
            cursor: pointer;
        }}
        .upload-form button:hover {{
            background-color: #27ae60;
        }}
    </style>
    <script>
        function deleteFile(fileName) {{
            if (confirm('Êtes-vous sûr de vouloir supprimer ' + fileName + ' ?')) {{
                fetch(fileName, {{
                    method: 'DELETE'
                }}).then(response => {{
                    if (response.ok) {{
                        window.location.reload();
                    }} else {{
                        alert('Échec de la suppression du fichier');
                    }}
                }});
            }}
        }}

        function openDirectory(dirName) {{
            window.location.href = dirName;
        }}

        function openFile(fileName) {{
            window.location.href = fileName;
        }}
    </script>
</head>
<body>
    <h1>Interface HTTP</h1>
    <h2>Contenu du répertoire</h2>
    <ul class="file-list">
        {file_list_html}
    </ul>
    <div class="upload-form">
        <h2>Uploader un fichier</h2>
        <form action="{request_path}" method="post" enctype="multipart/form-data">
            <input type="file" name="file" required>
            <button type="submit">Uploader</button>
        </form>
    </div>
</body>
</html>
        "#,
        file_list_html = file_list_html,
        request_path = request_path
    )
}
