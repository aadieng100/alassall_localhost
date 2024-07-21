pub fn get_interface_html() -> &'static str {
    r#"
<!DOCTYPE html>
<html lang="fr">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Interface HTTP</title>
    <style>
        body {
            font-family: Arial, sans-serif;
            margin: 20px;
        }
        .form-container {
            margin-bottom: 20px;
        }
        .form-container label {
            display: block;
            margin: 10px 0 5px;
        }
        .form-container input, .form-container button {
            display: block;
            width: 100%;
            padding: 10px;
            margin: 5px 0;
        }
        .form-container button {
            background-color: #007bff;
            color: white;
            border: none;
            cursor: pointer;
        }
        .form-container button:hover {
            background-color: #0056b3;
        }
        .response {
            margin-top: 20px;
            padding: 10px;
            border: 1px solid #ddd;
            background-color: #f9f9f9;
        }
    </style>
</head>
<body>
    <h1>Interface HTTP</h1>
    
    <!-- Formulaire GET -->
    <div class="form-container">
        <h2>GET Request</h2>
        <form action="/" method="get">
            <label for="getFile">Nom du fichier:</label>
            <input type="text" id="getFile" name="file" placeholder="Entrez le nom du fichier">
            <button type="submit">Envoyer GET</button>
        </form>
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

    <!-- Formulaire DELETE -->
    <div class="form-container">
        <h2>DELETE Request</h2>
        <form action="/" method="post">
            <input type="hidden" name="_method" value="DELETE">
            <label for="deleteFile">Nom du fichier à supprimer:</label>
            <input type="text" id="deleteFile" name="file" placeholder="Entrez le nom du fichier">
            <button type="submit">Envoyer DELETE</button>
        </form>
    </div>
</body>
</html>
    "#
}
