use std::fs;
use std::path::Path;

pub fn get_interface_html(root_directory: &str) -> String {
    let mut file_list_html = String::new();

    if let Ok(entries) = fs::read_dir(root_directory) {
        for entry in entries {
            if let Ok(entry) = entry {
                if let Some(file_name) = entry.path().file_name() {
                    if let Some(file_name_str) = file_name.to_str() {
                        file_list_html.push_str(&format!(
                            r#"
                            <li class="file-item">
                                <a href="/{file_name_str}">{file_name_str}</a>
                                <form id="delete_{file_name_str}" action="/{file_name_str}" method="post" style="display: inline;">
                                    <input type="hidden" name="_method" value="DELETE">
                                    <button type="submit">Supprimer</button>
                                </form>
                            </li>
                            "#,
                            file_name_str = file_name_str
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
            display: flex;
            flex-direction: column;
            align-items: center;
            justify-content: center;
            height: 100vh;
            margin: 0;
        }}
        .container {{
            width: 80%;
            max-width: 800px;
        }}
        .form-container {{
            margin-bottom: 20px;
            text-align: center;
        }}
        .form-container label {{
            display: block;
            margin: 10px 0 5px;
        }}
        .form-container input, .form-container button {{
            display: block;
            width: 100%;
            padding: 10px;
            margin: 5px 0;
        }}
        .form-container button {{
            background-color: #007bff;
            color: white;
            border: none;
            cursor: pointer;
        }}
        .form-container button:hover {{
            background-color: #0056b3;
        }}
        .response {{
            margin-top: 20px;
            padding: 10px;
            border: 1px solid #ddd;
            background-color: #f9f9f9;
        }}
        ul {{
            list-style-type: none;
            padding: 0;
            margin: 0;
        }}
        li.file-item {{
            margin: 5px 0;
            display: flex;
            justify-content: space-between;
            align-items: center;
        }}
        li.file-item a {{
            color: #007bff;
            text-decoration: none;
            flex-grow: 1;
        }}
        li.file-item a:hover {{
            text-decoration: underline;
        }}
        li.file-item form {{
            margin-left: 10px;
        }}
        .form-container h2 {{
            text-align: center;
        }}
    </style>
</head>
<body>
    <div class="container">
        <h1>Interface HTTP</h1>

        <!-- Liste des fichiers -->
        <div class="form-container">
            <h2>Fichiers dans le répertoire racine</h2>
            <ul>
                {file_list_html}
            </ul>
        </div>

        <!-- Formulaire POST -->
        <div class="form-container">
            <h2>POST Request</h2>
            <form action="/" method="post" enctype="multipart/form-data">
                <label for="postFile">Sélectionnez le fichier à uploader:</label>
                <input type="file" id="postFile" name="file">
                <button type="submit">Envoyer POST</button>
            </form>
        </div>
    </div>
</body>
</html>
        "#,
        file_list_html = file_list_html
    )
}
